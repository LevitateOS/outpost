//! Remote desktop service of one Outpost session.
//!
//! The compositor starts it with a private socket and a shared frame. It offers
//! the desktop to allowed applications, such as an RDP server, through the
//! standard portal, PipeWire and libei. It has no authority of its own.
mod input;
mod link;
mod portal;
mod video;

use link::{Link, SharedFrame};
use outpost_platform::remote_desktop::{FRAME_FD, Lines, Request, SOCKET_FD, Update};
use pipewire as pw;
use std::{
    cell::RefCell,
    collections::HashMap,
    env,
    error::Error,
    fs::File,
    io::{self, Read},
    os::{
        fd::{AsRawFd, FromRawFd},
        unix::net::UnixStream,
    },
    path::PathBuf,
    process::Command as Process,
    rc::Rc,
    sync::mpsc,
    time::{Duration, Instant},
};
use video::{Cursor, VideoStream};

/// RDP and similar servers can be started with the desktop through this unit.
const TARGET: &str = "outpost-remote-desktop.target";
/// How long a slow viewer may hold back the next frame.
const FRAME_PATIENCE: Duration = Duration::from_millis(250);
/// Pauses between attempts to reach a viewer without a free buffer. They grow,
/// so a viewer that hangs costs next to nothing.
const FIRST_PAUSE: Duration = Duration::from_millis(4);
const LAST_PAUSE: Duration = Duration::from_millis(256);
/// When a new viewer gets the picture again, counted from its start. A server
/// may drop frames until its own client is ready, and a still desktop has no
/// next frame that would make up for it.
const REPEATS: [Duration; 4] = [
    Duration::from_millis(150),
    Duration::from_millis(500),
    Duration::from_millis(1500),
    Duration::from_millis(4000),
];

pub enum Command {
    Open {
        id: u64,
        reply: mpsc::Sender<Result<u32, String>>,
    },
    Close {
        id: u64,
    },
    /// Try to hand out what is waiting.
    Push,
    /// The same, after a pause for a viewer without a free buffer.
    Retry,
    /// Give this viewer the whole picture again.
    Repeat {
        id: u64,
    },
}

struct Engine {
    core: pw::core::CoreRc,
    commands: pw::channel::Sender<Command>,
    retry: mpsc::Sender<Duration>,
    /// How long to wait before the next attempt.
    pause: Duration,
    link: Link,
    frame: SharedFrame,
    streams: HashMap<u64, VideoStream>,
    cursor: Cursor,
    /// When the frame now in shared memory arrived, until it is released.
    held_since: Option<Instant>,
}

impl Engine {
    fn command(&mut self, command: Command) {
        match command {
            Command::Open { id, reply } => {
                let first = self.streams.is_empty();
                let failed = reply.clone();
                // Callbacks run inside PipeWire calls, so they only queue work.
                let commands = self.commands.clone();
                match VideoStream::new(
                    &self.core,
                    self.frame.width,
                    self.frame.height,
                    move |node| {
                        let _ = reply.send(node);
                    },
                    move || {
                        let _ = commands.send(Command::Push);
                        repeat_thread(id, commands.clone());
                    },
                ) {
                    Ok(mut stream) => {
                        // Whatever is already in the frame is news to this viewer.
                        stream.everything(&self.frame);
                        self.streams.insert(id, stream);
                        if first {
                            self.link.send(Request::Start);
                        }
                    }
                    Err(error) => {
                        let _ = failed.send(Err(error.to_string()));
                    }
                }
            }
            Command::Close { id } => {
                if self.streams.remove(&id).is_some() && self.streams.is_empty() {
                    self.link.send(Request::Stop);
                }
                self.push();
            }
            Command::Push => self.push(),
            Command::Retry => {
                self.pause = longer(self.pause);
                self.push();
            }
            Command::Repeat { id } => {
                if let Some(stream) = self.streams.get_mut(&id) {
                    stream.everything(&self.frame);
                    self.push();
                }
            }
        }
    }

    fn update(&mut self, update: Update) {
        match update {
            Update::Frame(rects) => {
                let valid = rects
                    .into_iter()
                    .filter(|rect| rect.fits(self.frame.width, self.frame.height))
                    .collect::<Vec<_>>();
                for stream in self.streams.values_mut() {
                    stream.damage(&valid);
                }
                self.held_since = Some(Instant::now());
            }
            Update::Cursor { x, y } => {
                (self.cursor.x, self.cursor.y) = (x, y);
                self.cursor_changed(false);
            }
            Update::CursorImage(image) => {
                self.cursor.image = Some(Rc::new(image));
                self.cursor_changed(true);
            }
            Update::CursorHidden => {
                self.cursor.image = None;
                self.cursor_changed(true);
            }
        }
    }

    fn cursor_changed(&mut self, image: bool) {
        for stream in self.streams.values_mut() {
            stream.cursor_moved(image);
        }
    }

    fn push(&mut self) {
        for stream in self.streams.values_mut() {
            stream.push(&self.frame, &self.cursor);
        }
        if let Some(since) = self.held_since
            && (self.streams.values().all(|stream| !stream.owes_frame())
                || since.elapsed() >= FRAME_PATIENCE)
        {
            self.held_since = None;
            self.link.send(Request::FrameDone);
        }
        if self.held_since.is_some() || self.streams.values().any(VideoStream::waits) {
            let _ = self.retry.send(self.pause);
        } else {
            self.pause = FIRST_PAUSE;
        }
    }
}

fn longer(pause: Duration) -> Duration {
    (pause * 2).min(LAST_PAUSE)
}

/// Nothing runs here while nothing is waiting.
fn retry_thread(commands: pw::channel::Sender<Command>) -> io::Result<mpsc::Sender<Duration>> {
    let (sender, receiver) = mpsc::channel();
    std::thread::Builder::new()
        .name("outpost-remote-retry".to_owned())
        .spawn(move || {
            while let Ok(pause) = receiver.recv() {
                std::thread::sleep(pause);
                while receiver.try_recv().is_ok() {}
                if commands.send(Command::Retry).is_err() {
                    return;
                }
            }
        })?;
    Ok(sender)
}

/// Ends by itself after the last repeat.
fn repeat_thread(id: u64, commands: pw::channel::Sender<Command>) {
    let spawned = std::thread::Builder::new()
        .name("outpost-remote-repeat".to_owned())
        .spawn(move || {
            let mut passed = Duration::ZERO;
            for moment in REPEATS {
                std::thread::sleep(moment - passed);
                passed = moment;
                if commands.send(Command::Repeat { id }).is_err() {
                    return;
                }
            }
        });
    if let Err(error) = spawned {
        tracing::warn!(%error, "the first picture will not be repeated");
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "outpost_remote_desktop=info".into()),
        )
        .init();
    let mut arguments = env::args().skip(1);
    let mut size = || -> Option<u32> { arguments.next()?.parse().ok() };
    let (Some(width), Some(height)) = (size(), size()) else {
        return Err("this program is started by the Outpost compositor".into());
    };
    let allow_file = PathBuf::from(arguments.next().ok_or("no allow list was named")?);

    // SAFETY: the compositor passes exactly these two descriptors, and nothing
    // else in this process has used them yet.
    let (socket, memory) = unsafe {
        (
            UnixStream::from_raw_fd(SOCKET_FD),
            File::from_raw_fd(FRAME_FD),
        )
    };
    for descriptor in [socket.as_raw_fd(), memory.as_raw_fd()] {
        // SAFETY: fcntl only changes a flag of an open descriptor.
        if unsafe { libc::fcntl(descriptor, libc::F_SETFD, libc::FD_CLOEXEC) } != 0 {
            return Err(io::Error::last_os_error().into());
        }
    }
    let frame = SharedFrame::map(&memory, width, height)?;
    let link = Link::new(socket.try_clone()?);

    pw::init();
    let main_loop = pw::main_loop::MainLoopRc::new(None)?;
    // The end of the login also ends the target, so no server stays behind.
    // Threads take over the blocked signals, so this comes before the first one.
    let _signals = [
        pw::loop_::Signal::TERM,
        pw::loop_::Signal::INT,
        pw::loop_::Signal::HUP,
    ]
    .map(|signal| {
        let quit = main_loop.clone();
        main_loop
            .loop_()
            .add_signal_local(signal, move || quit.quit())
    });
    let context = pw::context::ContextRc::new(&main_loop, None)?;
    let core = context.connect_rc(None)?;
    let quit = main_loop.clone();
    let _core_listener = core
        .add_listener_local()
        .error(move |id, _, _, message| {
            tracing::warn!(id, message, "PipeWire error");
            if id == pw::core::PW_ID_CORE {
                quit.quit();
            }
        })
        .register();

    let (commands, receiver) = pw::channel::channel();
    let engine = Rc::new(RefCell::new(Engine {
        core: core.clone(),
        retry: retry_thread(commands.clone())?,
        pause: FIRST_PAUSE,
        commands: commands.clone(),
        link: link.clone(),
        frame,
        streams: HashMap::new(),
        cursor: Cursor::default(),
        held_since: None,
    }));

    let commanded = engine.clone();
    let _commands = receiver.attach(main_loop.loop_(), move |command| {
        commanded.borrow_mut().command(command);
    });

    let updated = engine.clone();
    let quit = main_loop.clone();
    let lines = RefCell::new(Lines::default());
    let _socket = main_loop.loop_().add_io(
        socket,
        pw::spa::support::system::IoFlags::IN,
        move |socket| {
            let mut bytes = [0; 64 * 1024];
            let received = match socket.read(&mut bytes) {
                Ok(0) => None,
                Ok(count) => lines.borrow_mut().push(&bytes[..count]),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => return,
                Err(_) => None,
            };
            let Some(received) = received else {
                tracing::info!("the compositor closed the connection");
                quit.quit();
                return;
            };
            let mut engine = updated.borrow_mut();
            for line in received {
                match Update::parse(&line) {
                    Some(update) => engine.update(update),
                    None => tracing::warn!("ignored a malformed update"),
                }
            }
            engine.push();
        },
    );

    let portal = portal::Portal::new(commands, link, input::Region { width, height }, allow_file);
    let _bus = portal.serve()?;
    tracing::info!(
        width,
        height,
        "remote desktop is available to allowed applications"
    );
    // The portal looks for its backends when it starts. A server that comes
    // with the desktop starts after that.
    std::thread::spawn(|| {
        systemctl(&["try-restart", "xdg-desktop-portal.service"]);
        systemctl(&["start", TARGET]);
    });
    main_loop.run();
    // The portal keeps the general target alive, and with it the portal's choice
    // of backends. The next login may be another desktop.
    systemctl(&["stop", "--no-block", TARGET, "graphical-session.target"]);
    Ok(())
}

fn systemctl(arguments: &[&str]) {
    match Process::new("systemctl")
        .arg("--user")
        .args(arguments)
        .status()
    {
        Ok(status) if status.success() => {}
        result => tracing::warn!(?arguments, ?result, "systemd did not follow"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_viewer_that_hangs_is_asked_less_and_less() {
        let mut pause = FIRST_PAUSE;
        for _ in 0..20 {
            assert!(longer(pause) >= pause);
            pause = longer(pause);
        }
        assert_eq!(pause, LAST_PAUSE);
    }

    #[test]
    fn repeats_come_in_order() {
        assert!(REPEATS.is_sorted());
    }
}
