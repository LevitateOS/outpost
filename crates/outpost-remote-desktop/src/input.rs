//! libei server for one session: one virtual pointer and one virtual keyboard.
use crate::link::Link;
use calloop::{EventLoop, LoopSignal, PostAction};
use enumflags2::BitFlags;
use outpost_platform::remote_desktop::Request;
use reis::{
    calloop::{EisRequestSource, EisRequestSourceEvent},
    eis::{self, button::ButtonState, device::DeviceType, keyboard::KeyState},
    request::{Connection, Device, DeviceCapability, EisRequest},
};
use std::{io, os::unix::net::UnixStream, sync::mpsc, time::Duration};

#[derive(Clone, Copy)]
pub struct Region {
    pub width: u32,
    pub height: u32,
}

/// Stops the session's input thread when dropped.
pub struct InputServer {
    signal: LoopSignal,
}

impl Drop for InputServer {
    fn drop(&mut self) {
        self.signal.stop();
        self.signal.wakeup();
    }
}

impl InputServer {
    /// Returns the server and the client's end of the connection.
    pub fn start(link: Link, region: Region, mapping_id: String) -> io::Result<(Self, UnixStream)> {
        let (server, client) = UnixStream::pair()?;
        let (ready, signal) = mpsc::channel();
        std::thread::Builder::new()
            .name("outpost-remote-input".to_owned())
            .spawn(move || {
                if let Err(error) = run(server, link, region, mapping_id, &ready) {
                    tracing::warn!(%error, "remote input ended");
                }
            })?;
        let signal = signal
            .recv_timeout(Duration::from_secs(2))
            .map_err(|_| io::Error::other("remote input did not start"))?;
        Ok((Self { signal }, client))
    }
}

fn run(
    server: UnixStream,
    link: Link,
    region: Region,
    mapping_id: String,
    ready: &mpsc::Sender<LoopSignal>,
) -> io::Result<()> {
    server.set_nonblocking(true)?;
    let mut event_loop: EventLoop<()> = EventLoop::try_new().map_err(io::Error::other)?;
    let signal = event_loop.get_signal();
    let mut devices = Devices::default();
    let source = EisRequestSource::new(eis::Context::new(server)?, 1);
    let closed = signal.clone();
    event_loop
        .handle()
        .insert_source(source, move |event, connection, ()| {
            let keep = match event {
                Ok(EisRequestSourceEvent::Connected) => {
                    let _ = connection.add_seat(Some("outpost-remote"), capabilities());
                    true
                }
                Ok(EisRequestSourceEvent::Request(request)) => {
                    devices.handle(connection, request, &link, region, &mapping_id)
                }
                Err(error) => {
                    tracing::warn!(%error, "remote input client broke the protocol");
                    false
                }
            };
            let _ = connection.flush();
            if keep {
                Ok(PostAction::Continue)
            } else {
                closed.stop();
                Ok(PostAction::Remove)
            }
        })
        .map_err(|error| io::Error::other(error.to_string()))?;
    let _ = ready.send(signal);
    event_loop
        .run(None, &mut (), |()| {})
        .map_err(io::Error::other)
}

fn pointer_capabilities() -> BitFlags<DeviceCapability> {
    DeviceCapability::PointerAbsolute | DeviceCapability::Button | DeviceCapability::Scroll
}

fn capabilities() -> BitFlags<DeviceCapability> {
    pointer_capabilities() | DeviceCapability::Keyboard
}

#[derive(Default)]
struct Devices {
    pointer: Option<Device>,
    keyboard: Option<Device>,
}

impl Devices {
    fn handle(
        &mut self,
        _connection: &Connection,
        request: EisRequest,
        link: &Link,
        region: Region,
        mapping_id: &str,
    ) -> bool {
        match request {
            EisRequest::Disconnect => return false,
            EisRequest::Bind(bind) => {
                if self.pointer.is_none()
                    && bind
                        .capabilities
                        .contains(DeviceCapability::PointerAbsolute)
                {
                    let device = bind.seat.add_device(
                        Some("Outpost remote pointer"),
                        DeviceType::Virtual,
                        pointer_capabilities() & bind.capabilities,
                        |device| {
                            let device = device.device();
                            // The mapping ID belongs to the region that follows it.
                            device.region_mapping_id(mapping_id);
                            device.region(0, 0, region.width, region.height, 1.0);
                        },
                    );
                    device.resumed();
                    self.pointer = Some(device);
                }
                if self.keyboard.is_none() && bind.capabilities.contains(DeviceCapability::Keyboard)
                {
                    let device = bind.seat.add_device(
                        Some("Outpost remote keyboard"),
                        DeviceType::Virtual,
                        DeviceCapability::Keyboard.into(),
                        |_| {},
                    );
                    device.resumed();
                    self.keyboard = Some(device);
                }
            }
            other => {
                if let Some(request) = translate(&other, region) {
                    link.send(request);
                }
            }
        }
        true
    }
}

fn translate(request: &EisRequest, region: Region) -> Option<Request> {
    Some(match request {
        EisRequest::PointerMotionAbsolute(motion) => {
            position(motion.dx_absolute, motion.dy_absolute, region)?
        }
        EisRequest::Button(button) => Request::Button {
            code: button.button,
            pressed: button.state == ButtonState::Press,
        },
        EisRequest::ScrollDiscrete(scroll) => Request::Wheel {
            x: scroll.discrete_dx,
            y: scroll.discrete_dy,
        },
        EisRequest::ScrollDelta(scroll) => Request::Scroll {
            x: scroll.dx.into(),
            y: scroll.dy.into(),
        },
        EisRequest::KeyboardKey(key) => Request::Key {
            code: key.key,
            pressed: key.state == KeyState::Press,
        },
        _ => return None,
    })
}

fn position(x: f32, y: f32, region: Region) -> Option<Request> {
    if !x.is_finite() || !y.is_finite() {
        return None;
    }
    Some(Request::Motion {
        x: (f64::from(x) / f64::from(region.width)).clamp(0.0, 1.0),
        y: (f64::from(y) / f64::from(region.height)).clamp(0.0, 1.0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pointer_positions_are_fractions_of_the_output() {
        let region = Region {
            width: 3840,
            height: 2160,
        };
        assert_eq!(
            position(1920.0, 540.0, region),
            Some(Request::Motion { x: 0.5, y: 0.25 })
        );
        assert_eq!(
            position(-5.0, 9999.0, region),
            Some(Request::Motion { x: 0.0, y: 1.0 })
        );
        assert_eq!(position(f32::NAN, 0.0, region), None);
    }
}
