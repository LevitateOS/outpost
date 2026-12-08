use std::{
    io::{self, Write},
    sync::Arc,
    time::Duration,
};

use smithay::{
    backend::{
        drm::{self, DrmDeviceFd},
        session::{Session, libseat::LibSeatSession},
        udev::primary_gpu,
    },
    delegate_compositor, delegate_seat, delegate_shm, delegate_xdg_shell,
    input::{Seat, SeatHandler, SeatState},
    reexports::{
        calloop::{EventLoop, Interest, Mode, PostAction, generic::Generic},
        drm::{
            buffer::{Buffer, DrmFourcc},
            control::{self, Device as ControlDevice, ModeTypeFlags, connector, crtc},
        },
        rustix::fs::OFlags,
        wayland_protocols::xdg::shell::server::xdg_toplevel,
        wayland_server::{
            Client, Display, DisplayHandle,
            backend::{ClientData, ClientId, DisconnectReason},
            protocol::{wl_buffer, wl_seat, wl_surface::WlSurface},
        },
    },
    utils::{DeviceFd, Serial},
    wayland::{
        buffer::BufferHandler,
        compositor::{CompositorClientState, CompositorHandler, CompositorState},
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
    seat_state: SeatState<Self>,
    _seat: Seat<Self>,
    _session: LibSeatSession,
    _output: DirectOutput,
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

    fn commit(&mut self, _surface: &WlSurface) {}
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
        });
        surface.send_configure();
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

    fn focus_changed(&mut self, _seat: &Seat<Self>, _focused: Option<&WlSurface>) {}

    fn cursor_image(
        &mut self,
        _seat: &Seat<Self>,
        _image: smithay::input::pointer::CursorImageStatus,
    ) {
    }
}

delegate_compositor!(State);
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
    let mut seat_state = SeatState::new();
    let seat = seat_state.new_wl_seat(&display_handle, "outpost");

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
        seat_state,
        _seat: seat,
        _session: session,
        _output: output,
    };

    tracing::info!(socket = ?socket_name, "Outpost owns the direct Wayland session");
    announce(&format!(
        "Outpost direct Wayland socket active: {}",
        socket_name.to_string_lossy()
    ))?;
    loop {
        event_loop.dispatch(Some(Duration::from_secs(1)), &mut state)?;
        state.display_handle.flush_clients()?;
    }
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
    })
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
}
