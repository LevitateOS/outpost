//! Remote desktop: shares finished frames with, and takes input from, the
//! `outpost-remote-desktop` service. Only that child process holds the socket.
//! Its input takes the same path as the keyboard and mouse of the seat, so
//! locking, idle handling, shortcuts and focus have one implementation.
use super::*;
use outpost_platform::remote_desktop::{
    self as protocol, CursorImage, FRAME_FD, Lines, Request, SOCKET_FD, Update,
};
use smithay::backend::input::{
    AbsolutePositionEvent, AxisRelativeDirection, Device, DeviceCapability, InputBackend, KeyState,
    KeyboardKeyEvent, PointerAxisEvent, PointerButtonEvent, PointerMotionAbsoluteEvent,
    UnusedEvent,
};
use std::os::{fd::FromRawFd, unix::process::CommandExt};

const SERVICE: &str = "outpost-remote-desktop";
/// A service that lets this much pile up has stopped reading.
const MAX_UNSENT: usize = 4 * 1024 * 1024;
const MAX_DAMAGE_RECTS: usize = 16;

/// The frame both processes map. Written here, read by the service.
struct SharedFrame {
    file: File,
    address: *mut u8,
    length: usize,
    stride: usize,
}

impl SharedFrame {
    fn new(size: Size<i32, Physical>) -> io::Result<Self> {
        let stride = size.w as usize * 4;
        let length = stride * size.h as usize;
        // SAFETY: memfd_create returns a new descriptor that File then owns; the
        // mapping covers exactly the length the file was given.
        unsafe {
            let descriptor = libc::memfd_create(
                c"outpost-remote-frame".as_ptr(),
                libc::MFD_CLOEXEC | libc::MFD_ALLOW_SEALING,
            );
            if descriptor < 0 {
                return Err(io::Error::last_os_error());
            }
            let file = File::from_raw_fd(descriptor);
            file.set_len(length as u64)?;
            // Neither side can shrink the file under the other's mapping.
            if libc::fcntl(
                descriptor,
                libc::F_ADD_SEALS,
                libc::F_SEAL_SHRINK | libc::F_SEAL_GROW | libc::F_SEAL_SEAL,
            ) != 0
            {
                return Err(io::Error::last_os_error());
            }
            let address = libc::mmap(
                std::ptr::null_mut(),
                length,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_SHARED,
                descriptor,
                0,
            );
            if address == libc::MAP_FAILED {
                return Err(io::Error::last_os_error());
            }
            Ok(Self {
                file,
                address: address.cast(),
                length,
                stride,
            })
        }
    }

    fn pixels(&mut self) -> &mut [u8] {
        // SAFETY: the mapping lives as long as self, and the service only reads
        // between a frame message and its answer, when nothing is written here.
        unsafe { std::slice::from_raw_parts_mut(self.address, self.length) }
    }
}

impl Drop for SharedFrame {
    fn drop(&mut self) {
        // SAFETY: this is the mapping made in `new`.
        unsafe {
            libc::munmap(self.address.cast(), self.length);
        }
    }
}

pub(super) struct Remote {
    child: std::process::Child,
    socket: UnixStream,
    lines: Lines,
    unsent: Vec<u8>,
    frame: SharedFrame,
    size: Size<i32, Physical>,
    streaming: bool,
    frame_held: bool,
    cursor: Option<(hardware_cursor::ImageKey, (i32, i32))>,
    cursor_known: bool,
    held: Held,
}

impl Drop for Remote {
    fn drop(&mut self) {
        // The service holds no state worth a slow goodbye.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// What the remote side holds down, to release it when the viewer goes away.
#[derive(Default)]
struct Held {
    keys: BTreeSet<u32>,
    buttons: BTreeSet<u32>,
}

impl Held {
    /// Whether the event changes anything. Repeats and stray releases do not.
    fn change(set: &mut BTreeSet<u32>, code: u32, pressed: bool) -> bool {
        if pressed {
            set.insert(code)
        } else {
            set.remove(&code)
        }
    }

    fn release_all(&mut self) -> Vec<RemoteEvent> {
        std::mem::take(&mut self.keys)
            .into_iter()
            .map(|code| RemoteEvent::Key {
                code,
                pressed: false,
            })
            .chain(
                std::mem::take(&mut self.buttons)
                    .into_iter()
                    .map(|code| RemoteEvent::Button {
                        code,
                        pressed: false,
                    }),
            )
            .collect()
    }
}

fn permitted(policy: &MachinePolicy) -> bool {
    policy.capability_allowed(WorkspaceCapability::RemoteDesktop)
        && policy.capability_allowed(WorkspaceCapability::ScreenSharing)
}

impl Remote {
    /// `None` means that nobody turned remote desktop on.
    pub(super) fn start(
        preferences_path: &Path,
        policy: &MachinePolicy,
        size: Size<i32, Physical>,
    ) -> io::Result<Option<Self>> {
        let allow_file = preferences_path.with_file_name(protocol::ALLOW_FILE);
        let allowed = match fs::read_to_string(&allow_file) {
            Ok(contents) => !protocol::allowed_applications(&contents).is_empty(),
            Err(error) if error.kind() == io::ErrorKind::NotFound => false,
            Err(error) => return Err(error),
        };
        if !allowed {
            return Ok(None);
        }
        if !permitted(policy) {
            tracing::info!("the administrator's policy keeps remote desktop off");
            return Ok(None);
        }
        let frame = SharedFrame::new(size)?;
        let (socket, theirs) = UnixStream::pair()?;
        socket.set_nonblocking(true)?;
        let (socket_fd, frame_fd) = (theirs.as_raw_fd(), frame.file.as_raw_fd());
        let mut command = Command::new(SERVICE);
        command
            .args([size.w.to_string(), size.h.to_string()])
            .arg(&allow_file)
            .stdin(std::process::Stdio::null());
        // SAFETY: only async-signal-safe calls run between fork and exec. Both
        // descriptors first move out of the way of the numbers they end up at.
        unsafe {
            command.pre_exec(move || {
                let socket = libc::fcntl(socket_fd, libc::F_DUPFD_CLOEXEC, 10);
                let frame = libc::fcntl(frame_fd, libc::F_DUPFD_CLOEXEC, 10);
                if socket < 0
                    || frame < 0
                    || libc::dup2(socket, SOCKET_FD) < 0
                    || libc::dup2(frame, FRAME_FD) < 0
                {
                    return Err(io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let child = command.spawn()?;
        tracing::info!("remote desktop service started");
        Ok(Some(Self {
            child,
            socket,
            lines: Lines::default(),
            unsent: Vec::new(),
            frame,
            size,
            streaming: false,
            frame_held: false,
            cursor: None,
            cursor_known: false,
            held: Held::default(),
        }))
    }

    pub(super) fn event_socket(&self) -> io::Result<UnixStream> {
        self.socket.try_clone()
    }

    /// `None` when the service is gone or broke the protocol.
    fn receive(&mut self) -> Option<Vec<Request>> {
        let mut requests = Vec::new();
        let mut bytes = [0; 16 * 1024];
        loop {
            match self.socket.read(&mut bytes) {
                Ok(0) => return None,
                Ok(count) => {
                    for line in self.lines.push(&bytes[..count])? {
                        match Request::parse(&line) {
                            Some(request) => requests.push(request),
                            None => tracing::warn!("ignored a malformed remote request"),
                        }
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Some(requests),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => return None,
            }
        }
    }

    fn send(&mut self, update: &Update) {
        self.unsent.extend_from_slice(update.encode().as_bytes());
    }

    fn flush(&mut self) -> io::Result<()> {
        while !self.unsent.is_empty() {
            match self.socket.write(&self.unsent) {
                Ok(count) => {
                    self.unsent.drain(..count);
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error)
                    if error.kind() == io::ErrorKind::WouldBlock
                        && self.unsent.len() <= MAX_UNSENT =>
                {
                    break;
                }
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }
}

impl State {
    pub(super) fn receive_remote(&mut self) {
        let Some(remote) = self.remote.as_mut() else {
            return;
        };
        let Some(requests) = remote.receive() else {
            tracing::warn!("remote desktop service ended");
            self.end_remote();
            return;
        };
        for request in requests {
            self.remote_request(request);
        }
    }

    fn end_remote(&mut self) {
        self.release_remote_input();
        self.output.remote_damage = None;
        self.remote = None;
    }

    fn release_remote_input(&mut self) {
        let Some(remote) = self.remote.as_mut() else {
            return;
        };
        for event in remote.held.release_all() {
            // Releases always arrive, also when an idle screen would eat input.
            match event {
                RemoteEvent::Key { code, .. } => self.idle_runtime.held(0, code + 8, false),
                RemoteEvent::Button { code, .. } => self.idle_runtime.held(1, code, false),
                _ => {}
            }
            self.process_seat_input(event.into_input());
        }
    }

    fn remote_request(&mut self, request: Request) {
        let Some(remote) = self.remote.as_mut() else {
            return;
        };
        let event = match request {
            Request::Start => {
                remote.streaming = true;
                remote.frame_held = false;
                remote.cursor_known = false;
                self.output.remote_damage =
                    Some(vec![Rectangle::from_size(self.output.physical_size)]);
                // The viewer should not find a display that sleeps.
                self.idle_runtime.activity(Instant::now());
                if self.idle_runtime.display_asleep
                    && let Err(error) = self.set_display_sleep(false)
                {
                    tracing::warn!(%error, "display wake for remote desktop failed");
                }
                tracing::info!("remote desktop viewing started");
                return;
            }
            Request::Stop => {
                remote.streaming = false;
                self.release_remote_input();
                self.output.remote_damage = None;
                tracing::info!("remote desktop viewing ended");
                return;
            }
            Request::FrameDone => {
                remote.frame_held = false;
                return;
            }
            Request::Motion { x, y } => RemoteEvent::Motion { x, y },
            Request::Button { code, pressed } => {
                if !Held::change(&mut remote.held.buttons, code, pressed) {
                    return;
                }
                RemoteEvent::Button { code, pressed }
            }
            Request::Key { code, pressed } => {
                if !Held::change(&mut remote.held.keys, code, pressed) {
                    return;
                }
                RemoteEvent::Key { code, pressed }
            }
            Request::Wheel { x, y } => RemoteEvent::Wheel { x, y },
            Request::Scroll { x, y } => RemoteEvent::Scroll { x, y },
        };
        // Input counts only for someone who can see it land, and never while
        // another session owns the seat.
        if !remote.streaming || !self.output.device.is_active() {
            return;
        }
        let event = event.into_input();
        if self.input_deliverable(&event) {
            self.process_seat_input(event);
        }
    }

    /// Hands out the newest frame and pointer. Runs after rendering.
    pub(super) fn sync_remote(&mut self) {
        if self.remote.is_some() && !permitted(&self.machine_policy) {
            tracing::info!("the administrator's policy ended remote desktop");
            self.end_remote();
        }
        if let Err(error) = self.try_sync_remote() {
            tracing::warn!(%error, "remote desktop stopped");
            self.end_remote();
        }
    }

    fn try_sync_remote(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let Some(remote) = self.remote.as_mut() else {
            return Ok(());
        };
        if remote.streaming && self.output.device.is_active() {
            let cursor = self
                .output
                .cursor
                .as_ref()
                .and_then(hardware_cursor::HardwareCursor::announced);
            if !remote.cursor_known || cursor != remote.cursor {
                let image_changed = !remote.cursor_known
                    || cursor.map(|(key, _)| key) != remote.cursor.map(|(key, _)| key);
                if image_changed {
                    let image = self
                        .output
                        .cursor
                        .as_ref()
                        .filter(|_| cursor.is_some())
                        .and_then(hardware_cursor::HardwareCursor::remote_image);
                    remote.send(&image.map_or(Update::CursorHidden, Update::CursorImage));
                }
                if let Some((_, (x, y))) = cursor {
                    remote.send(&Update::Cursor { x, y });
                }
                remote.cursor = cursor;
                remote.cursor_known = true;
            }
            if !remote.frame_held
                && let Some(damage) = self
                    .output
                    .remote_damage
                    .as_mut()
                    .filter(|damage| !damage.is_empty())
            {
                let rects = simplified(std::mem::take(damage), remote.size);
                if !rects.is_empty() {
                    let (stride, size) = (remote.frame.stride, remote.size);
                    self.output
                        .read_front(&rects, size, remote.frame.pixels(), stride)?;
                    remote.send(&Update::Frame(
                        rects.iter().map(|rect| protocol_rect(*rect)).collect(),
                    ));
                    remote.frame_held = true;
                }
            }
        }
        remote.flush()?;
        Ok(())
    }
}

/// Clips damage to the output. Many small parts become one, because every part
/// costs a separate readback.
fn simplified(
    damage: Vec<Rectangle<i32, Physical>>,
    size: Size<i32, Physical>,
) -> Vec<Rectangle<i32, Physical>> {
    let rects = disjoint_output_damage(damage, size);
    if rects.len() <= MAX_DAMAGE_RECTS {
        return rects;
    }
    rects
        .into_iter()
        .reduce(|all, rect| all.merge(rect))
        .into_iter()
        .collect()
}

fn protocol_rect(rect: Rectangle<i32, Physical>) -> protocol::Rect {
    protocol::Rect {
        x: rect.loc.x as u32,
        y: rect.loc.y as u32,
        width: rect.size.w as u32,
        height: rect.size.h as u32,
    }
}

pub(super) fn cursor_image(
    width: u32,
    height: u32,
    hot: i32,
    stride: usize,
    pixels: &[u8],
) -> CursorImage {
    let row = width as usize * 4;
    CursorImage {
        width,
        height,
        hot_x: hot,
        hot_y: hot,
        pixels: pixels
            .chunks_exact(stride)
            .take(height as usize)
            .flat_map(|line| &line[..row])
            .copied()
            .collect(),
    }
}

#[derive(Debug)]
pub(super) enum RemoteInput {}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(super) struct RemoteDevice;

impl Device for RemoteDevice {
    fn id(&self) -> String {
        "outpost-remote".to_owned()
    }
    fn name(&self) -> String {
        "Outpost remote desktop".to_owned()
    }
    fn has_capability(&self, capability: DeviceCapability) -> bool {
        matches!(
            capability,
            DeviceCapability::Keyboard | DeviceCapability::Pointer
        )
    }
    fn usb_id(&self) -> Option<(u32, u32)> {
        None
    }
    fn syspath(&self) -> Option<PathBuf> {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum RemoteEvent {
    Motion { x: f64, y: f64 },
    Button { code: u32, pressed: bool },
    Key { code: u32, pressed: bool },
    Wheel { x: i32, y: i32 },
    Scroll { x: f64, y: f64 },
}

impl RemoteEvent {
    fn into_input(self) -> InputEvent<RemoteInput> {
        match self {
            Self::Motion { x, y } => InputEvent::PointerMotionAbsolute {
                event: RemoteMotion { x, y, at: now() },
            },
            Self::Button { code, pressed } => InputEvent::PointerButton {
                event: RemoteButton {
                    code,
                    pressed,
                    at: now(),
                },
            },
            Self::Key { code, pressed } => InputEvent::Keyboard {
                event: RemoteKey {
                    code,
                    pressed,
                    at: now(),
                },
            },
            Self::Wheel { x, y } => InputEvent::PointerAxis {
                event: RemoteAxis {
                    x: f64::from(x),
                    y: f64::from(y),
                    wheel: true,
                    at: now(),
                },
            },
            Self::Scroll { x, y } => InputEvent::PointerAxis {
                event: RemoteAxis {
                    x,
                    y,
                    wheel: false,
                    at: now(),
                },
            },
        }
    }
}

/// The clock libinput uses, in microseconds.
fn now() -> u64 {
    let mut time = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: clock_gettime fills the timespec it is given.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &raw mut time) };
    time.tv_sec as u64 * 1_000_000 + time.tv_nsec as u64 / 1_000
}

#[derive(Debug)]
pub(super) struct RemoteKey {
    code: u32,
    pressed: bool,
    at: u64,
}
#[derive(Debug)]
pub(super) struct RemoteButton {
    code: u32,
    pressed: bool,
    at: u64,
}
#[derive(Debug)]
pub(super) struct RemoteMotion {
    x: f64,
    y: f64,
    at: u64,
}
#[derive(Debug)]
pub(super) struct RemoteAxis {
    x: f64,
    y: f64,
    wheel: bool,
    at: u64,
}

macro_rules! timed {
    ($($event:ty),*) => {$(
        impl Event<RemoteInput> for $event {
            fn time(&self) -> u64 {
                self.at
            }
            fn device(&self) -> RemoteDevice {
                RemoteDevice
            }
        }
    )*};
}
timed!(RemoteKey, RemoteButton, RemoteMotion, RemoteAxis);

impl KeyboardKeyEvent<RemoteInput> for RemoteKey {
    fn key_code(&self) -> smithay::backend::input::Keycode {
        // xkb key codes are evdev codes plus eight.
        (self.code + 8).into()
    }
    fn state(&self) -> KeyState {
        if self.pressed {
            KeyState::Pressed
        } else {
            KeyState::Released
        }
    }
    fn count(&self) -> u32 {
        u32::from(self.pressed)
    }
}

impl PointerButtonEvent<RemoteInput> for RemoteButton {
    fn button_code(&self) -> u32 {
        self.code
    }
    fn state(&self) -> ButtonState {
        if self.pressed {
            ButtonState::Pressed
        } else {
            ButtonState::Released
        }
    }
}

impl PointerMotionAbsoluteEvent<RemoteInput> for RemoteMotion {}
impl AbsolutePositionEvent<RemoteInput> for RemoteMotion {
    fn x(&self) -> f64 {
        self.x
    }
    fn y(&self) -> f64 {
        self.y
    }
    fn x_transformed(&self, width: i32) -> f64 {
        self.x * f64::from(width)
    }
    fn y_transformed(&self, height: i32) -> f64 {
        self.y * f64::from(height)
    }
}

impl RemoteAxis {
    fn value(&self, axis: Axis) -> f64 {
        match axis {
            Axis::Horizontal => self.x,
            Axis::Vertical => self.y,
        }
    }
}

impl PointerAxisEvent<RemoteInput> for RemoteAxis {
    fn amount(&self, axis: Axis) -> Option<f64> {
        let value = self.value(axis);
        // libinput reports 15 degrees for one wheel notch.
        (value != 0.0).then_some(if self.wheel { value / 8.0 } else { value })
    }
    fn amount_v120(&self, axis: Axis) -> Option<f64> {
        let value = self.value(axis);
        (self.wheel && value != 0.0).then_some(value)
    }
    fn source(&self) -> AxisSource {
        if self.wheel {
            AxisSource::Wheel
        } else {
            AxisSource::Continuous
        }
    }
    fn relative_direction(&self, _axis: Axis) -> AxisRelativeDirection {
        AxisRelativeDirection::Identical
    }
}

impl InputBackend for RemoteInput {
    type Device = RemoteDevice;
    type KeyboardKeyEvent = RemoteKey;
    type PointerAxisEvent = RemoteAxis;
    type PointerButtonEvent = RemoteButton;
    type PointerMotionEvent = UnusedEvent;
    type PointerMotionAbsoluteEvent = RemoteMotion;
    type GestureSwipeBeginEvent = UnusedEvent;
    type GestureSwipeUpdateEvent = UnusedEvent;
    type GestureSwipeEndEvent = UnusedEvent;
    type GesturePinchBeginEvent = UnusedEvent;
    type GesturePinchUpdateEvent = UnusedEvent;
    type GesturePinchEndEvent = UnusedEvent;
    type GestureHoldBeginEvent = UnusedEvent;
    type GestureHoldEndEvent = UnusedEvent;
    type TouchDownEvent = UnusedEvent;
    type TouchUpEvent = UnusedEvent;
    type TouchMotionEvent = UnusedEvent;
    type TouchCancelEvent = UnusedEvent;
    type TouchFrameEvent = UnusedEvent;
    type TabletToolAxisEvent = UnusedEvent;
    type TabletToolProximityEvent = UnusedEvent;
    type TabletToolTipEvent = UnusedEvent;
    type TabletToolButtonEvent = UnusedEvent;
    type SwitchToggleEvent = UnusedEvent;
    type SpecialEvent = UnusedEvent;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: i32, y: i32, w: i32, h: i32) -> Rectangle<i32, Physical> {
        Rectangle::new((x, y).into(), (w, h).into())
    }

    #[test]
    fn a_leaving_viewer_releases_what_it_holds() {
        let mut held = Held::default();
        assert!(Held::change(&mut held.keys, 29, true));
        assert!(!Held::change(&mut held.keys, 29, true));
        assert!(!Held::change(&mut held.keys, 30, false));
        assert!(Held::change(&mut held.buttons, 0x110, true));
        assert_eq!(
            held.release_all(),
            [
                RemoteEvent::Key {
                    code: 29,
                    pressed: false
                },
                RemoteEvent::Button {
                    code: 0x110,
                    pressed: false
                }
            ]
        );
        assert!(held.release_all().is_empty());
    }

    #[test]
    fn remote_events_match_the_units_of_real_devices() {
        let InputEvent::Keyboard { event } = (RemoteEvent::Key {
            code: 30,
            pressed: true,
        })
        .into_input() else {
            panic!("a key is a keyboard event");
        };
        assert_eq!(event.key_code().raw(), 38);
        assert_eq!(event.state(), KeyState::Pressed);

        let InputEvent::PointerAxis { event } = (RemoteEvent::Wheel { x: 0, y: -120 }).into_input()
        else {
            panic!("a wheel is an axis event");
        };
        assert_eq!(event.amount(Axis::Vertical), Some(-15.0));
        assert_eq!(event.amount_v120(Axis::Vertical), Some(-120.0));
        assert_eq!(event.amount(Axis::Horizontal), None);

        let InputEvent::PointerMotionAbsolute { event } =
            (RemoteEvent::Motion { x: 0.5, y: 1.0 }).into_input()
        else {
            panic!("a motion is absolute");
        };
        assert_eq!(
            event.position_transformed((1920, 1080).into()),
            (960.0, 1080.0).into()
        );
    }

    #[test]
    fn damage_is_clipped_and_bounded() {
        let size = (100, 100).into();
        assert!(simplified(vec![rect(200, 200, 5, 5)], size).is_empty());
        assert_eq!(
            simplified(vec![rect(90, 90, 50, 50)], size),
            [rect(90, 90, 10, 10)]
        );
        let many = (0..40).map(|i| rect(i * 2, i * 2, 1, 1)).collect();
        assert_eq!(simplified(many, size), [rect(0, 0, 79, 79)]);
    }

    #[test]
    fn cursor_rows_are_packed() {
        let image = cursor_image(
            1,
            2,
            3,
            8,
            &[1, 2, 3, 4, 0, 0, 0, 0, 5, 6, 7, 8, 0, 0, 0, 0],
        );
        assert_eq!(image.pixels, [1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!((image.hot_x, image.hot_y), (3, 3));
    }

    #[test]
    fn both_permissions_are_needed() {
        let open = MachinePolicy::default();
        assert!(permitted(&open));
        for name in ["remote-desktop", "screen-sharing"] {
            let contents = open
                .canonical()
                .replace(&format!(",{name}"), "")
                .replace(&format!("{name},"), "");
            assert!(
                !permitted(&MachinePolicy::parse(&contents).unwrap()),
                "{name}"
            );
        }
    }

    #[test]
    fn the_shared_frame_has_the_output_size() {
        let mut frame = SharedFrame::new((8, 4).into()).unwrap();
        assert_eq!(frame.pixels().len(), 8 * 4 * 4);
        assert!(frame.file.set_len(1).is_err());
    }
}
