use std::{
    io::{self, Write},
    os::fd::OwnedFd,
    process::{Command, Stdio},
    sync::Arc,
    time::{Duration, Instant},
};

use smithay::{
    backend::{
        allocator::Fourcc,
        drm::{self, DrmDeviceFd},
        input::{
            AbsolutePositionEvent, ButtonState, Event, InputBackend, InputEvent, KeyboardKeyEvent,
            PointerButtonEvent, PointerMotionEvent,
        },
        libinput::{LibinputInputBackend, LibinputSessionInterface},
        renderer::{
            Bind, Color32F, Frame, Renderer,
            element::{
                Kind,
                memory::{MemoryRenderBuffer, MemoryRenderBufferRenderElement},
                surface::{WaylandSurfaceRenderElement, render_elements_from_surface_tree},
            },
            pixman::PixmanRenderer,
            utils::{draw_render_elements, on_commit_buffer_handler},
        },
        session::{Session, libseat::LibSeatSession},
        udev::primary_gpu,
    },
    delegate_compositor, delegate_data_device, delegate_output, delegate_seat, delegate_shm,
    delegate_xdg_shell,
    input::{Seat, SeatHandler, SeatState},
    output::{Mode as OutputMode, Output, PhysicalProperties, Subpixel},
    reexports::{
        calloop::{EventLoop, Interest, Mode, PostAction, generic::Generic},
        drm::{
            buffer::{Buffer, DrmFourcc},
            control::{self, Device as ControlDevice, ModeTypeFlags, connector, crtc},
        },
        input::Libinput,
        rustix::fs::OFlags,
        wayland_protocols::xdg::shell::server::xdg_toplevel,
        wayland_server::{
            Client, Display, DisplayHandle, Resource,
            backend::{ClientData, ClientId, DisconnectReason},
            protocol::{wl_buffer, wl_seat, wl_surface::WlSurface},
        },
    },
    utils::{
        DeviceFd, Logical, Physical, Point, Rectangle, SERIAL_COUNTER, Serial, Size, Transform,
    },
    wayland::{
        buffer::BufferHandler,
        compositor::{
            CompositorClientState, CompositorHandler, CompositorState, SurfaceAttributes,
            TraversalAction, with_surface_tree_downward,
        },
        output::{OutputHandler, OutputManagerState},
        selection::{
            SelectionHandler,
            data_device::{
                ClientDndGrabHandler, DataDeviceHandler, DataDeviceState, ServerDndGrabHandler,
                set_data_device_focus,
            },
        },
        shell::xdg::{
            PopupSurface, PositionerState, ToplevelSurface, XdgShellHandler, XdgShellState,
        },
        shm::{ShmHandler, ShmState},
        socket::ListeningSocketSource,
    },
};

struct DirectOutput {
    device: drm::DrmDevice,
    crtc: crtc::Handle,
    framebuffer: control::framebuffer::Handle,
    buffer: control::dumbbuffer::DumbBuffer,
    size: Size<i32, Physical>,
}

impl DirectOutput {
    fn render(
        &mut self,
        renderer: &mut PixmanRenderer,
        workspaces: &[MemoryRenderBuffer; 2],
    ) -> Result<(), Box<dyn std::error::Error>> {
        let pitch = self.buffer.pitch() as usize;
        let mut mapping = self.device.map_dumb_buffer(&mut self.buffer)?;
        let bytes = mapping.as_mut();
        // SAFETY: the Pixman image is dropped before the DRM mapping below.
        // The pitch and dimensions come from the same dumb buffer allocation.
        let mut image: pixman::Image<'static, 'static> = unsafe {
            pixman::Image::from_raw_mut(
                pixman::FormatCode::X8R8G8B8,
                self.size.w as usize,
                self.size.h as usize,
                bytes.as_mut_ptr().cast(),
                pitch,
                false,
            )?
        };
        let damage = Rectangle::from_size(self.size);
        let cards = overview_cards(self.size);
        let elements = workspaces
            .iter()
            .enumerate()
            .map(|(index, workspace)| {
                let card = cards[index];
                MemoryRenderBufferRenderElement::from_buffer(
                    renderer,
                    card.loc.to_f64().to_physical(1.0),
                    workspace,
                    None,
                    None,
                    Some(card.size),
                    Kind::Unspecified,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut target = renderer.bind(&mut image)?;
        let mut frame = renderer.render(&mut target, self.size, Transform::Normal)?;
        frame.clear(Color32F::new(0.035, 0.028, 0.025, 1.0), &[damage])?;
        draw_render_elements(&mut frame, 1.0, &elements, &[damage])?;
        frame.finish()?.wait()?;
        Ok(())
    }
}

impl Drop for DirectOutput {
    fn drop(&mut self) {
        let _ = self.device.set_crtc(self.crtc, None, (0, 0), &[], None);
        let _ = self.device.destroy_framebuffer(self.framebuffer);
        let _ = self.device.destroy_dumb_buffer(self.buffer);
    }
}

struct State {
    display_handle: DisplayHandle,
    compositor_state: CompositorState,
    xdg_shell_state: XdgShellState,
    shm_state: ShmState,
    _output_manager_state: OutputManagerState,
    data_device_state: DataDeviceState,
    seat_state: SeatState<Self>,
    seat: Seat<Self>,
    pointer_location: Point<f64, Logical>,
    renderer: PixmanRenderer,
    dirty: bool,
    overview_announced: bool,
    start_time: Instant,
    _session: LibSeatSession,
    output: DirectOutput,
    _wl_output: Output,
    workspaces: [MemoryRenderBuffer; 2],
}

impl State {
    fn surfaces(&self) -> Vec<WlSurface> {
        self.xdg_shell_state
            .toplevel_surfaces()
            .iter()
            .map(|surface| surface.wl_surface().clone())
            .collect()
    }

    fn overview_target(&self) -> Option<(WlSurface, Point<f64, Logical>)> {
        let (index, workspace_point) = overview_hit(self.output.size, self.pointer_location)?;
        self.surfaces()
            .get(index)
            .cloned()
            .map(|surface| (surface, workspace_point))
    }

    fn render_if_dirty(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if !self.dirty {
            return Ok(());
        }
        let surfaces = self
            .xdg_shell_state
            .toplevel_surfaces()
            .iter()
            .map(|surface| surface.wl_surface().clone())
            .collect::<Vec<_>>();
        for index in 0..self.workspaces.len() {
            render_workspace(
                &mut self.renderer,
                &mut self.workspaces[index],
                surfaces.get(index),
                self.output.size,
                index,
            )?;
        }
        self.output.render(&mut self.renderer, &self.workspaces)?;
        if surfaces.len() >= self.workspaces.len() && !self.overview_announced {
            tracing::info!(
                workspaces = self.workspaces.len(),
                "Outpost Overview is sampling two live Workspace framebuffers"
            );
            announce("Outpost Overview active: 2 live Workspace framebuffers")?;
            std::fs::write(
                "/run/user/1000/outpost-overview-ready",
                b"2 live Workspace framebuffers\n",
            )?;
            self.overview_announced = true;
        }
        let elapsed = self.start_time.elapsed().as_millis() as u32;
        for surface in &surfaces {
            send_frames(surface, elapsed);
        }
        self.dirty = false;
        Ok(())
    }

    fn process_input<I: InputBackend>(&mut self, event: InputEvent<I>) {
        match event {
            InputEvent::Keyboard { event } => {
                let serial = SERIAL_COUNTER.next_serial();
                let time = event.time_msec();
                if let Some(keyboard) = self.seat.get_keyboard() {
                    keyboard.input::<(), _>(
                        self,
                        event.key_code(),
                        event.state(),
                        serial,
                        time,
                        |_, _, _| smithay::input::keyboard::FilterResult::Forward,
                    );
                }
            }
            InputEvent::PointerMotion { event } => {
                self.pointer_location += event.delta();
                self.clamp_pointer();
                self.send_pointer_motion(event.time_msec());
            }
            InputEvent::PointerMotionAbsolute { event } => {
                self.pointer_location = event.position_transformed(self.output.size.to_logical(1));
                self.send_pointer_motion(event.time_msec());
            }
            InputEvent::PointerButton { event } => {
                let serial = SERIAL_COUNTER.next_serial();
                if event.state() == ButtonState::Pressed
                    && let Some((surface, _)) = self.overview_target()
                    && let Some(keyboard) = self.seat.get_keyboard()
                {
                    keyboard.set_focus(self, Some(surface), serial);
                }
                if let Some(pointer) = self.seat.get_pointer() {
                    pointer.button(
                        self,
                        &smithay::input::pointer::ButtonEvent {
                            button: event.button_code(),
                            state: event.state(),
                            serial,
                            time: event.time_msec(),
                        },
                    );
                    pointer.frame(self);
                }
            }
            _ => {}
        }
    }

    fn clamp_pointer(&mut self) {
        self.pointer_location.x = self
            .pointer_location
            .x
            .clamp(0.0, self.output.size.w as f64);
        self.pointer_location.y = self
            .pointer_location
            .y
            .clamp(0.0, self.output.size.h as f64);
    }

    fn send_pointer_motion(&mut self, time: u32) {
        if let Some(pointer) = self.seat.get_pointer() {
            let target = self.overview_target();
            let event_location = target
                .as_ref()
                .map(|(_, workspace_point)| *workspace_point)
                .unwrap_or(self.pointer_location);
            let under = target.map(|(surface, _)| (surface, (0.0, 0.0).into()));
            pointer.motion(
                self,
                under,
                &smithay::input::pointer::MotionEvent {
                    location: event_location,
                    serial: SERIAL_COUNTER.next_serial(),
                    time,
                },
            );
            pointer.frame(self);
        }
    }
}

fn overview_cards(size: Size<i32, Physical>) -> [Rectangle<i32, Logical>; 2] {
    let margin = 32;
    let gap = 24;
    let card_width = (size.w - margin * 2 - gap) / 2;
    let card_height = (card_width * size.h / size.w).min(size.h - margin * 2);
    let card_y = (size.h - card_height) / 2;
    [
        Rectangle::new((margin, card_y).into(), (card_width, card_height).into()),
        Rectangle::new(
            (margin + card_width + gap, card_y).into(),
            (card_width, card_height).into(),
        ),
    ]
}

fn overview_hit(
    size: Size<i32, Physical>,
    point: Point<f64, Logical>,
) -> Option<(usize, Point<f64, Logical>)> {
    overview_cards(size)
        .into_iter()
        .enumerate()
        .find(|(_, card)| card.to_f64().contains(point))
        .map(|(index, card)| {
            let local = point - card.loc.to_f64();
            let workspace = Point::from((
                local.x * f64::from(size.w) / f64::from(card.size.w),
                local.y * f64::from(size.h) / f64::from(card.size.h),
            ));
            (index, workspace)
        })
}

#[derive(Default)]
struct WaylandClientState {
    compositor_state: CompositorClientState,
}

impl ClientData for WaylandClientState {
    fn initialized(&self, _client_id: ClientId) {}

    fn disconnected(&self, _client_id: ClientId, _reason: DisconnectReason) {}
}

impl BufferHandler for State {
    fn buffer_destroyed(&mut self, _buffer: &wl_buffer::WlBuffer) {}
}

impl CompositorHandler for State {
    fn compositor_state(&mut self) -> &mut CompositorState {
        &mut self.compositor_state
    }

    fn client_compositor_state<'a>(&self, client: &'a Client) -> &'a CompositorClientState {
        &client
            .get_data::<WaylandClientState>()
            .expect("Outpost client data")
            .compositor_state
    }

    fn commit(&mut self, surface: &WlSurface) {
        on_commit_buffer_handler::<Self>(surface);
        self.dirty = true;
    }
}

impl ShmHandler for State {
    fn shm_state(&self) -> &ShmState {
        &self.shm_state
    }
}

impl XdgShellHandler for State {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.xdg_shell_state
    }

    fn new_toplevel(&mut self, surface: ToplevelSurface) {
        surface.with_pending_state(|state| {
            state.states.set(xdg_toplevel::State::Activated);
            state.size = Some(self.output.size.to_logical(1));
        });
        surface.send_configure();
        self.dirty = true;
    }

    fn new_popup(&mut self, _surface: PopupSurface, _positioner: PositionerState) {}

    fn grab(&mut self, _surface: PopupSurface, _seat: wl_seat::WlSeat, _serial: Serial) {}

    fn reposition_request(
        &mut self,
        _surface: PopupSurface,
        _positioner: PositionerState,
        _token: u32,
    ) {
    }
}

impl SeatHandler for State {
    type KeyboardFocus = WlSurface;
    type PointerFocus = WlSurface;
    type TouchFocus = WlSurface;

    fn seat_state(&mut self) -> &mut SeatState<Self> {
        &mut self.seat_state
    }

    fn focus_changed(&mut self, seat: &Seat<Self>, focused: Option<&WlSurface>) {
        let client = focused.and_then(|surface| self.display_handle.get_client(surface.id()).ok());
        set_data_device_focus(&self.display_handle, seat, client);
    }

    fn cursor_image(
        &mut self,
        _seat: &Seat<Self>,
        _image: smithay::input::pointer::CursorImageStatus,
    ) {
    }
}

impl OutputHandler for State {}

impl SelectionHandler for State {
    type SelectionUserData = ();
}

impl DataDeviceHandler for State {
    fn data_device_state(&self) -> &DataDeviceState {
        &self.data_device_state
    }
}

impl ClientDndGrabHandler for State {}

impl ServerDndGrabHandler for State {
    fn send(&mut self, _mime_type: String, _fd: OwnedFd, _seat: Seat<Self>) {}
}

delegate_compositor!(State);
delegate_data_device!(State);
delegate_output!(State);
delegate_seat!(State);
delegate_shm!(State);
delegate_xdg_shell!(State);

fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "outpost_compositor_spike=info,smithay=warn".into()),
        )
        .init();
    let _ = std::fs::remove_file("/run/user/1000/outpost-overview-ready");

    let mut event_loop: EventLoop<State> = EventLoop::try_new()?;
    let display: Display<State> = Display::new()?;
    let display_handle = display.handle();

    let (mut session, session_notifier) = LibSeatSession::new()?;
    event_loop
        .handle()
        .insert_source(session_notifier, |_, _, _| {})?;

    let output = create_direct_output(&mut session)?;
    let compositor_state = CompositorState::new::<State>(&display_handle);
    let xdg_shell_state = XdgShellState::new::<State>(&display_handle);
    let shm_state = ShmState::new::<State>(&display_handle, vec![]);
    let output_manager_state = OutputManagerState::new_with_xdg_output::<State>(&display_handle);
    let data_device_state = DataDeviceState::new::<State>(&display_handle);
    let mode = OutputMode {
        size: output.size,
        refresh: 60_000,
    };
    let wl_output = Output::new(
        "Outpost-1".to_string(),
        PhysicalProperties {
            size: (0, 0).into(),
            subpixel: Subpixel::Unknown,
            make: "Outpost".into(),
            model: "QEMU".into(),
        },
    );
    wl_output.create_global::<State>(&display_handle);
    wl_output.change_current_state(
        Some(mode),
        Some(Transform::Normal),
        None,
        Some((0, 0).into()),
    );
    wl_output.set_preferred(mode);
    let mut seat_state = SeatState::new();
    let mut seat = seat_state.new_wl_seat(&display_handle, "outpost");
    seat.add_keyboard(Default::default(), 200, 25)?;
    seat.add_pointer();

    let mut libinput_context =
        Libinput::new_with_udev::<LibinputSessionInterface<LibSeatSession>>(session.clone().into());
    libinput_context
        .udev_assign_seat(&session.seat())
        .map_err(|()| io::Error::other("libinput could not assign the Outpost seat"))?;
    let libinput_backend = LibinputInputBackend::new(libinput_context);
    event_loop
        .handle()
        .insert_source(libinput_backend, |event, _, state| {
            state.process_input(event)
        })?;

    let socket = ListeningSocketSource::new_auto()?;
    let socket_name = socket.socket_name().to_os_string();
    event_loop
        .handle()
        .insert_source(socket, |stream, _, state| {
            state
                .display_handle
                .insert_client(stream, Arc::new(WaylandClientState::default()))
                .expect("insert Wayland client");
        })?;

    event_loop.handle().insert_source(
        Generic::new(display, Interest::READ, Mode::Level),
        |_, display, state| {
            // SAFETY: the display remains registered in this event source for
            // the full event-loop lifetime.
            unsafe {
                display.get_mut().dispatch_clients(state)?;
            }
            Ok(PostAction::Continue)
        },
    )?;

    let mut state = State {
        display_handle,
        compositor_state,
        xdg_shell_state,
        shm_state,
        _output_manager_state: output_manager_state,
        data_device_state,
        seat_state,
        seat,
        pointer_location: (0.0, 0.0).into(),
        renderer: PixmanRenderer::new()?,
        dirty: false,
        overview_announced: false,
        start_time: Instant::now(),
        _session: session,
        output,
        _wl_output: wl_output,
        workspaces: [
            MemoryRenderBuffer::new(
                Fourcc::Xrgb8888,
                (mode.size.w, mode.size.h),
                1,
                Transform::Normal,
                None,
            ),
            MemoryRenderBuffer::new(
                Fourcc::Xrgb8888,
                (mode.size.w, mode.size.h),
                1,
                Transform::Normal,
                None,
            ),
        ],
    };

    tracing::info!(socket = ?socket_name, "Outpost owns the direct Wayland session");
    announce(&format!(
        "Outpost direct Wayland socket active: {}",
        socket_name.to_string_lossy()
    ))?;
    let client = Command::new("ptyxis")
        .arg("--standalone")
        .env("WAYLAND_DISPLAY", &socket_name)
        .env("GDK_BACKEND", "wayland")
        .env("GSK_RENDERER", "cairo")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    tracing::info!(pid = client.id(), "launched controlled Ptyxis client");
    let browser = Command::new("firefox")
        .args(["--new-instance", "--no-remote", "about:blank"])
        .env("WAYLAND_DISPLAY", &socket_name)
        .env("MOZ_ENABLE_WAYLAND", "1")
        .env("MOZ_WEBRENDER", "0")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    tracing::info!(pid = browser.id(), "launched controlled Firefox client");
    loop {
        event_loop.dispatch(Some(Duration::from_secs(1)), &mut state)?;
        state.render_if_dirty()?;
        state.display_handle.flush_clients()?;
    }
}

fn render_workspace(
    renderer: &mut PixmanRenderer,
    workspace: &mut MemoryRenderBuffer,
    surface: Option<&WlSurface>,
    size: Size<i32, Physical>,
    index: usize,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut context = workspace.render();
    context.draw(|bytes| -> Result<_, Box<dyn std::error::Error>> {
        // SAFETY: the image and renderer frame are dropped before this draw
        // closure returns and releases the Workspace framebuffer slice.
        let mut image: pixman::Image<'static, 'static> = unsafe {
            pixman::Image::from_raw_mut(
                pixman::FormatCode::X8R8G8B8,
                size.w as usize,
                size.h as usize,
                bytes.as_mut_ptr().cast(),
                size.w as usize * 4,
                false,
            )?
        };
        let elements = surface
            .into_iter()
            .flat_map(|surface| {
                render_elements_from_surface_tree(
                    renderer,
                    surface,
                    (0, 0),
                    1.0,
                    1.0,
                    Kind::Unspecified,
                )
            })
            .collect::<Vec<WaylandSurfaceRenderElement<PixmanRenderer>>>();
        let damage = Rectangle::from_size(size);
        let mut target = renderer.bind(&mut image)?;
        let mut frame = renderer.render(&mut target, size, Transform::Normal)?;
        let background = if index == 0 {
            Color32F::new(0.07, 0.05, 0.04, 1.0)
        } else {
            Color32F::new(0.04, 0.055, 0.07, 1.0)
        };
        frame.clear(background, &[damage])?;
        draw_render_elements(&mut frame, 1.0, &elements, &[damage])?;
        frame.finish()?.wait()?;
        Ok(vec![Rectangle::from_size((size.w, size.h).into())])
    })?;
    Ok(())
}

fn create_direct_output(
    session: &mut LibSeatSession,
) -> Result<DirectOutput, Box<dyn std::error::Error>> {
    let path = primary_gpu(session.seat())?
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no DRM GPU found"))?;
    tracing::info!(device = %path.display(), "opening direct DRM device");
    let fd = session.open(
        &path,
        OFlags::RDWR | OFlags::CLOEXEC | OFlags::NOCTTY | OFlags::NONBLOCK,
    )?;
    let fd = DrmDeviceFd::new(DeviceFd::from(fd));
    let (device, _notifier) = drm::DrmDevice::new(fd, false)?;

    let resources = device.resource_handles()?;
    let connector = resources
        .connectors()
        .iter()
        .filter_map(|handle| device.get_connector(*handle, true).ok())
        .find(|connector| connector.state() == connector::State::Connected)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no connected DRM output"))?;
    let mode = connector
        .modes()
        .iter()
        .find(|mode| mode.mode_type().contains(ModeTypeFlags::PREFERRED))
        .or_else(|| connector.modes().first())
        .copied()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "DRM output has no mode"))?;
    let crtc = select_crtc(&device, &resources, &connector)?;
    let (width, height) = mode.size();
    let mut buffer = device.create_dumb_buffer(
        (u32::from(width), u32::from(height)),
        DrmFourcc::Xrgb8888,
        32,
    )?;
    {
        let pitch = buffer.pitch() as usize;
        let mut mapping = device.map_dumb_buffer(&mut buffer)?;
        paint_outpost(mapping.as_mut(), pitch, width.into(), height.into());
    }
    let framebuffer = device.add_framebuffer(&buffer, 24, 32)?;
    device.set_crtc(
        crtc,
        Some(framebuffer),
        (0, 0),
        &[connector.handle()],
        Some(mode),
    )?;
    tracing::info!(?crtc, width, height, "Outpost direct framebuffer active");
    announce(&format!(
        "Outpost direct framebuffer active: {width}x{height}"
    ))?;

    Ok(DirectOutput {
        device,
        crtc,
        framebuffer,
        buffer,
        size: (i32::from(width), i32::from(height)).into(),
    })
}

fn send_frames(surface: &WlSurface, time: u32) {
    with_surface_tree_downward(
        surface,
        (),
        |_, _, &()| TraversalAction::DoChildren(()),
        |_, states, &()| {
            for callback in states
                .cached_state
                .get::<SurfaceAttributes>()
                .current()
                .frame_callbacks
                .drain(..)
            {
                callback.done(time);
            }
        },
        |_, _, &()| true,
    );
}

fn announce(message: &str) -> io::Result<()> {
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "{message}")?;
    stdout.flush()
}

fn select_crtc(
    device: &drm::DrmDevice,
    resources: &control::ResourceHandles,
    connector: &connector::Info,
) -> Result<crtc::Handle, Box<dyn std::error::Error>> {
    if let Some(encoder) = connector
        .current_encoder()
        .and_then(|handle| device.get_encoder(handle).ok())
        && let Some(crtc) = encoder.crtc()
    {
        return Ok(crtc);
    }
    for handle in connector.encoders() {
        let encoder = device.get_encoder(*handle)?;
        if let Some(crtc) = resources
            .filter_crtcs(encoder.possible_crtcs())
            .first()
            .copied()
        {
            return Ok(crtc);
        }
    }
    Err(io::Error::new(io::ErrorKind::NotFound, "connector has no usable CRTC").into())
}

fn paint_outpost(bytes: &mut [u8], pitch: usize, width: usize, height: usize) {
    for y in 0..height {
        for x in 0..width {
            let offset = y * pitch + x * 4;
            let horizon = y as f32 / height.max(1) as f32;
            let glow = (x as f32 / width.max(1) as f32 - 0.64).abs();
            bytes[offset] = (44.0 + 34.0 * (1.0 - glow).max(0.0)) as u8;
            bytes[offset + 1] = (28.0 + 22.0 * (1.0 - horizon)) as u8;
            bytes[offset + 2] = (18.0 + 18.0 * (1.0 - horizon)) as u8;
            bytes[offset + 3] = 0;
        }
    }

    let card_width = width.saturating_mul(3) / 5;
    let card_height = height / 3;
    let card_x = (width.saturating_sub(card_width)) / 2;
    let card_y = (height.saturating_sub(card_height)) / 2;
    fill_rect(
        bytes,
        pitch,
        width,
        height,
        card_x,
        card_y,
        card_width,
        card_height,
        [32, 27, 23],
    );
    fill_rect(
        bytes,
        pitch,
        width,
        height,
        card_x,
        card_y,
        8,
        card_height,
        [196, 122, 72],
    );

    let scale = (height / 90).clamp(3, 12);
    draw_text(
        bytes,
        pitch,
        width,
        height,
        card_x + card_width / 10,
        card_y + card_height / 3,
        scale,
        "OUTPOST",
        [238, 232, 224],
    );
    draw_text(
        bytes,
        pitch,
        width,
        height,
        card_x + card_width / 10,
        card_y + card_height * 2 / 3,
        (scale / 2).max(2),
        "DIRECT WAYLAND SESSION",
        [174, 164, 153],
    );
}

#[allow(clippy::too_many_arguments)]
fn fill_rect(
    bytes: &mut [u8],
    pitch: usize,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    rect_width: usize,
    rect_height: usize,
    rgb: [u8; 3],
) {
    for row in y..(y + rect_height).min(height) {
        for column in x..(x + rect_width).min(width) {
            let offset = row * pitch + column * 4;
            bytes[offset] = rgb[2];
            bytes[offset + 1] = rgb[1];
            bytes[offset + 2] = rgb[0];
            bytes[offset + 3] = 0;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_text(
    bytes: &mut [u8],
    pitch: usize,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    scale: usize,
    text: &str,
    rgb: [u8; 3],
) {
    let mut cursor = x;
    for character in text.chars() {
        let glyph = glyph(character);
        for (row, bits) in glyph.iter().copied().enumerate() {
            for column in 0..5 {
                if bits & (1 << (4 - column)) != 0 {
                    fill_rect(
                        bytes,
                        pitch,
                        width,
                        height,
                        cursor + column * scale,
                        y + row * scale,
                        scale,
                        scale,
                        rgb,
                    );
                }
            }
        }
        cursor += 6 * scale;
    }
}

fn glyph(character: char) -> [u8; 7] {
    match character {
        'A' => [0x0e, 0x11, 0x11, 0x1f, 0x11, 0x11, 0x11],
        'C' => [0x0e, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0e],
        'D' => [0x1e, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1e],
        'E' => [0x1f, 0x10, 0x10, 0x1e, 0x10, 0x10, 0x1f],
        'I' => [0x1f, 0x04, 0x04, 0x04, 0x04, 0x04, 0x1f],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1f],
        'N' => [0x11, 0x19, 0x19, 0x15, 0x13, 0x13, 0x11],
        'O' => [0x0e, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0e],
        'P' => [0x1e, 0x11, 0x11, 0x1e, 0x10, 0x10, 0x10],
        'R' => [0x1e, 0x11, 0x11, 0x1e, 0x14, 0x12, 0x11],
        'S' => [0x0f, 0x10, 0x10, 0x0e, 0x01, 0x01, 0x1e],
        'T' => [0x1f, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0e],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1b, 0x11],
        'Y' => [0x11, 0x11, 0x0a, 0x04, 0x04, 0x04, 0x04],
        ' ' => [0; 7],
        _ => [0x1f, 0x01, 0x02, 0x04, 0x08, 0x00, 0x08],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splash_renderer_is_deterministic_and_nonempty() {
        let mut first = vec![0; 320 * 200 * 4];
        let mut second = vec![0; 320 * 200 * 4];
        paint_outpost(&mut first, 320 * 4, 320, 200);
        paint_outpost(&mut second, 320 * 4, 320, 200);
        assert_eq!(first, second);
        assert!(first.iter().any(|byte| *byte != 0));
    }

    #[test]
    fn overview_hit_uses_the_render_card_transform() {
        let size = Size::<i32, Physical>::from((1280, 800));
        let cards = overview_cards(size);
        let point = Point::from((
            f64::from(cards[1].loc.x) + f64::from(cards[1].size.w) / 2.0,
            f64::from(cards[1].loc.y) + f64::from(cards[1].size.h) / 2.0,
        ));
        let (index, workspace) = overview_hit(size, point).expect("second card target");
        assert_eq!(index, 1);
        assert_eq!(workspace, Point::from((640.0, 400.0)));
        assert!(overview_hit(size, (0.0, 0.0).into()).is_none());
    }
}
