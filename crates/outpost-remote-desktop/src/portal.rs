//! xdg-desktop-portal backend: ScreenCast and RemoteDesktop.
use crate::{
    Command,
    input::{InputServer, Region},
    link::Link,
};
use outpost_platform::remote_desktop::allowed_applications;
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard, mpsc},
    time::Duration,
};
use zbus::{
    blocking::Connection,
    fdo, interface,
    message::Header,
    names::BusName,
    zvariant::{ObjectPath, OwnedFd, OwnedObjectPath, OwnedValue, Value},
};

pub const BUS_NAME: &str = "org.freedesktop.impl.portal.desktop.outpost";
const PATH: &str = "/org/freedesktop/portal/desktop";
const FRONTEND: &str = "org.freedesktop.portal.Desktop";
const DEVICES: u32 = 1 | 2; // keyboard, pointer
const MONITOR: u32 = 1;
const CURSOR_METADATA: u32 = 4;
const SUCCESS: u32 = 0;
const REFUSED: u32 = 2;

type Options = HashMap<String, OwnedValue>;
type Reply = (u32, HashMap<String, Value<'static>>);

struct Session {
    application: String,
    control: bool,
    devices: u32,
    stream: Option<u64>,
    input: Option<InputServer>,
}

struct Shared {
    sessions: Mutex<HashMap<OwnedObjectPath, Session>>,
    commands: pipewire::channel::Sender<Command>,
    link: Link,
    region: Region,
    allow_file: PathBuf,
    next_stream: Mutex<u64>,
}

#[derive(Clone)]
pub struct Portal(Arc<Shared>);

impl Portal {
    pub fn new(
        commands: pipewire::channel::Sender<Command>,
        link: Link,
        region: Region,
        allow_file: PathBuf,
    ) -> Self {
        Self(Arc::new(Shared {
            sessions: Mutex::default(),
            commands,
            link,
            region,
            allow_file,
            next_stream: Mutex::new(1),
        }))
    }

    pub fn serve(&self) -> zbus::Result<Connection> {
        zbus::blocking::connection::Builder::session()?
            .serve_at(PATH, ScreenCast(self.clone()))?
            .serve_at(PATH, RemoteDesktop(self.clone()))?
            .name(BUS_NAME)?
            .build()
    }

    fn sessions(&self) -> MutexGuard<'_, HashMap<OwnedObjectPath, Session>> {
        self.0.sessions.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Read again for every session, so a removed ID counts at once.
    fn allows(&self, application: &str) -> bool {
        std::fs::read_to_string(&self.0.allow_file)
            .is_ok_and(|contents| allowed_applications(&contents).contains(application))
    }

    async fn create(
        &self,
        server: &zbus::ObjectServer,
        path: OwnedObjectPath,
        application: String,
        control: bool,
    ) -> fdo::Result<Reply> {
        if !self.allows(&application) {
            tracing::warn!(application, "remote desktop refused: not on the allow list");
            return Ok((REFUSED, HashMap::new()));
        }
        if self.sessions().contains_key(&path) {
            return Ok((REFUSED, HashMap::new()));
        }
        server
            .at(
                path.clone(),
                PortalSession {
                    portal: self.clone(),
                    path: path.clone(),
                },
            )
            .await?;
        self.sessions().insert(
            path,
            Session {
                application,
                control,
                devices: 0,
                stream: None,
                input: None,
            },
        );
        Ok((SUCCESS, HashMap::new()))
    }

    fn start(&self, path: &OwnedObjectPath, application: &str, control: bool) -> Reply {
        let refused = (REFUSED, HashMap::new());
        let devices = {
            let sessions = self.sessions();
            match sessions.get(path) {
                Some(session)
                    if session.application == application
                        && session.control == control
                        && session.stream.is_none()
                        && self.allows(application) =>
                {
                    session.devices
                }
                _ => return refused,
            }
        };
        let id = {
            let mut next = self.0.next_stream.lock().unwrap_or_else(|e| e.into_inner());
            *next += 1;
            *next
        };
        let (reply, node) = mpsc::channel();
        if self.0.commands.send(Command::Open { id, reply }).is_err() {
            return refused;
        }
        let node = match node.recv_timeout(Duration::from_secs(5)) {
            Ok(Ok(node)) => node,
            other => {
                tracing::warn!(?other, "no video stream for the session");
                let _ = self.0.commands.send(Command::Close { id });
                return refused;
            }
        };
        match self.sessions().get_mut(path) {
            Some(session) => session.stream = Some(id),
            None => {
                let _ = self.0.commands.send(Command::Close { id });
                return refused;
            }
        }
        tracing::info!(application, control, node, "remote desktop session started");
        let size = (self.0.region.width as i32, self.0.region.height as i32);
        let properties: HashMap<String, Value<'static>> = HashMap::from([
            ("position".to_owned(), Value::from((0_i32, 0_i32))),
            ("size".to_owned(), Value::from(size)),
            ("source_type".to_owned(), Value::from(MONITOR)),
            ("mapping_id".to_owned(), Value::from(mapping_id(id))),
        ]);
        let mut results: HashMap<String, Value<'static>> =
            HashMap::from([("streams".to_owned(), Value::from(vec![(node, properties)]))]);
        if control {
            results.insert("devices".to_owned(), Value::from(devices));
            results.insert("clipboard_enabled".to_owned(), Value::from(false));
        }
        (SUCCESS, results)
    }

    fn connect_input(&self, path: &OwnedObjectPath, application: &str) -> fdo::Result<OwnedFd> {
        let mut sessions = self.sessions();
        let session = sessions
            .get_mut(path)
            .filter(|s| s.application == application && s.control && s.devices != 0)
            .ok_or_else(|| fdo::Error::AccessDenied("no such control session".to_owned()))?;
        let (Some(stream), None) = (session.stream, session.input.as_ref()) else {
            return Err(fdo::Error::Failed(
                "the session is not started, or already has input".to_owned(),
            ));
        };
        let (server, client) =
            InputServer::start(self.0.link.clone(), self.0.region, mapping_id(stream))
                .map_err(|error| fdo::Error::Failed(error.to_string()))?;
        session.input = Some(server);
        Ok(std::os::fd::OwnedFd::from(client).into())
    }

    fn close(&self, path: &OwnedObjectPath) {
        let session = self.sessions().remove(path);
        if let Some(session) = session {
            drop(session.input);
            if let Some(id) = session.stream {
                let _ = self.0.commands.send(Command::Close { id });
            }
            tracing::info!(
                application = session.application,
                "remote desktop session ended"
            );
        }
    }
}

fn mapping_id(stream: u64) -> String {
    format!("outpost-{stream}")
}

/// Only the portal frontend knows which application really asks.
async fn from_frontend(connection: &zbus::Connection, header: &Header<'_>) -> fdo::Result<()> {
    let owner = fdo::DBusProxy::new(connection)
        .await?
        .get_name_owner(BusName::try_from(FRONTEND).map_err(zbus::Error::from)?)
        .await?;
    if header.sender().is_some_and(|sender| *sender == *owner) {
        Ok(())
    } else {
        Err(fdo::Error::AccessDenied(
            "only the desktop portal may ask".to_owned(),
        ))
    }
}

struct PortalSession {
    portal: Portal,
    path: OwnedObjectPath,
}

#[interface(name = "org.freedesktop.impl.portal.Session")]
impl PortalSession {
    async fn close(
        &self,
        #[zbus(connection)] connection: &zbus::Connection,
        #[zbus(header)] header: Header<'_>,
        #[zbus(object_server)] server: &zbus::ObjectServer,
    ) -> fdo::Result<()> {
        from_frontend(connection, &header).await?;
        self.portal.close(&self.path);
        // Removal waits for this call to end, so it cannot happen inside it.
        let (server, path) = (server.clone(), self.path.clone());
        connection
            .executor()
            .spawn(
                async move {
                    let _ = server.remove::<PortalSession, _>(path).await;
                },
                "remove closed session",
            )
            .detach();
        Ok(())
    }

    #[zbus(property, name = "version")]
    fn version(&self) -> u32 {
        1
    }
}

struct ScreenCast(Portal);

#[interface(name = "org.freedesktop.impl.portal.ScreenCast")]
impl ScreenCast {
    #[allow(clippy::too_many_arguments)]
    async fn create_session(
        &self,
        _handle: ObjectPath<'_>,
        session_handle: OwnedObjectPath,
        app_id: String,
        _options: Options,
        #[zbus(connection)] connection: &zbus::Connection,
        #[zbus(header)] header: Header<'_>,
        #[zbus(object_server)] server: &zbus::ObjectServer,
    ) -> fdo::Result<Reply> {
        from_frontend(connection, &header).await?;
        self.0.create(server, session_handle, app_id, false).await
    }

    async fn select_sources(
        &self,
        _handle: ObjectPath<'_>,
        session_handle: OwnedObjectPath,
        app_id: String,
        options: Options,
        #[zbus(connection)] connection: &zbus::Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> fdo::Result<Reply> {
        from_frontend(connection, &header).await?;
        let types = option(&options, "types").unwrap_or(MONITOR);
        let known = self
            .0
            .sessions()
            .get(&session_handle)
            .is_some_and(|session| session.application == app_id);
        let accepted = known && types & MONITOR != 0;
        Ok((if accepted { SUCCESS } else { REFUSED }, HashMap::new()))
    }

    #[allow(clippy::too_many_arguments)]
    async fn start(
        &self,
        _handle: ObjectPath<'_>,
        session_handle: OwnedObjectPath,
        app_id: String,
        _parent_window: String,
        _options: Options,
        #[zbus(connection)] connection: &zbus::Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> fdo::Result<Reply> {
        from_frontend(connection, &header).await?;
        Ok(self.0.start(&session_handle, &app_id, false))
    }

    #[zbus(property)]
    fn available_source_types(&self) -> u32 {
        MONITOR
    }

    #[zbus(property)]
    fn available_cursor_modes(&self) -> u32 {
        CURSOR_METADATA
    }

    #[zbus(property, name = "version")]
    fn version(&self) -> u32 {
        5
    }
}

struct RemoteDesktop(Portal);

#[interface(name = "org.freedesktop.impl.portal.RemoteDesktop")]
impl RemoteDesktop {
    #[allow(clippy::too_many_arguments)]
    async fn create_session(
        &self,
        _handle: ObjectPath<'_>,
        session_handle: OwnedObjectPath,
        app_id: String,
        _options: Options,
        #[zbus(connection)] connection: &zbus::Connection,
        #[zbus(header)] header: Header<'_>,
        #[zbus(object_server)] server: &zbus::ObjectServer,
    ) -> fdo::Result<Reply> {
        from_frontend(connection, &header).await?;
        self.0.create(server, session_handle, app_id, true).await
    }

    async fn select_devices(
        &self,
        _handle: ObjectPath<'_>,
        session_handle: OwnedObjectPath,
        app_id: String,
        options: Options,
        #[zbus(connection)] connection: &zbus::Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> fdo::Result<Reply> {
        from_frontend(connection, &header).await?;
        let devices = option(&options, "types").unwrap_or(DEVICES) & DEVICES;
        let mut sessions = self.0.sessions();
        let Some(session) = sessions
            .get_mut(&session_handle)
            .filter(|s| s.application == app_id && s.control && s.stream.is_none())
        else {
            return Ok((REFUSED, HashMap::new()));
        };
        session.devices = devices;
        Ok((SUCCESS, HashMap::new()))
    }

    #[allow(clippy::too_many_arguments)]
    async fn start(
        &self,
        _handle: ObjectPath<'_>,
        session_handle: OwnedObjectPath,
        app_id: String,
        _parent_window: String,
        _options: Options,
        #[zbus(connection)] connection: &zbus::Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> fdo::Result<Reply> {
        from_frontend(connection, &header).await?;
        Ok(self.0.start(&session_handle, &app_id, true))
    }

    #[zbus(name = "ConnectToEIS")]
    async fn connect_to_eis(
        &self,
        session_handle: OwnedObjectPath,
        app_id: String,
        _options: Options,
        #[zbus(connection)] connection: &zbus::Connection,
        #[zbus(header)] header: Header<'_>,
    ) -> fdo::Result<OwnedFd> {
        from_frontend(connection, &header).await?;
        self.0.connect_input(&session_handle, &app_id)
    }

    #[zbus(property)]
    fn available_device_types(&self) -> u32 {
        DEVICES
    }

    #[zbus(property, name = "version")]
    fn version(&self) -> u32 {
        2
    }
}

fn option(options: &Options, name: &str) -> Option<u32> {
    options
        .get(name)
        .and_then(|value| u32::try_from(value).ok())
}
