#[cfg(target_os = "linux")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    linux::run()
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("outpost-login-manager runs only on Linux");
    std::process::exit(1);
}

#[cfg(target_os = "linux")]
mod linux {
    use std::{
        fs, io,
        os::{
            fd::{FromRawFd, OwnedFd},
            unix::{fs::PermissionsExt, net::UnixListener},
        },
        path::Path,
        process::{Child, Command, Stdio},
        thread,
        time::Duration,
    };

    use outpost_login_manager::{
        AuthenticationBackend, AuthenticationError, AuthenticationResponse, LoginManagerRequest,
        ManagedLogin, SecretBytes, Session, SystemAction, load_system_sessions,
        pam::PamBackend,
        read_login_manager_request,
        supervisor::{
            ACTIVE_SESSION_PATH, ActiveSession, process_start_time, remove_active_session,
            spawn_session, terminate_session, write_active_session,
        },
        write_authentication_response,
    };

    const SOCKET_PATH: &str = "/run/outpost/login-manager-v1.sock";
    const SESSION_DIRECTORY: &str = "/usr/share/wayland-sessions";
    const CONFIG_PATH: &str = "/etc/outpost/login-manager.conf";
    const PAM_SERVICE: &str = "outpost";
    const GREETER_PAM_SERVICE: &str = "outpost-greeter";
    const GREETER_USER: &str = "outpost-greeter";

    pub fn run() -> Result<(), Box<dyn std::error::Error>> {
        if unsafe { libc::geteuid() } != 0 {
            return Err("OLM must run as root".into());
        }
        fs::create_dir_all("/run/outpost")?;
        remove_active_session(Path::new(ACTIVE_SESSION_PATH))?;
        let sessions = load_system_sessions(Path::new(SESSION_DIRECTORY))?;
        if sessions.is_empty() {
            return Err("no trusted Wayland sessions are installed".into());
        }
        let default_session = configured_default_session(Path::new(CONFIG_PATH), &sessions);
        log_event(
            "manager-started",
            &format!("default_session={default_session}"),
        );

        loop {
            match login_cycle(&sessions, &default_session) {
                Ok(()) => log_event("cycle-complete", "reason=session-exited"),
                Err(error) => {
                    log_event("cycle-failed", &format!("class=runtime error={error}"));
                    thread::sleep(Duration::from_secs(1));
                }
            }
        }
    }

    fn login_cycle(sessions: &[Session], default_session: &str) -> io::Result<()> {
        let empty = SecretBytes::new(Vec::new()).map_err(io::Error::other)?;
        let mut greeter_backend = PamBackend::new(GREETER_PAM_SERVICE, "tty1", "outpost-greeter")
            .map_err(io::Error::other)?;
        let greeter_login = greeter_backend
            .authenticate(GREETER_USER, &empty)
            .map_err(io::Error::other)?;
        let socket = bind_socket(greeter_login.identity().uid, greeter_login.identity().gid)?;
        socket.set_nonblocking(true)?;
        let greeter_session = greeter_command(sessions, default_session);
        let greeter = spawn_greeter_worker(&greeter_session, greeter_login)?;
        log_event(
            "greeter-started",
            &format!("pid={} uid={}", greeter.pid, greeter.uid),
        );

        let (session, login, mut stream) = loop {
            let stream = match socket.accept() {
                Ok((stream, _)) => stream,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    if let Some(status) = worker_try_wait(greeter.pid)? {
                        return Err(io::Error::other(format!(
                            "greeter exited before authentication: {status}"
                        )));
                    }
                    thread::sleep(Duration::from_millis(40));
                    continue;
                }
                Err(error) => return Err(error),
            };
            stream.set_read_timeout(Some(Duration::from_secs(5)))?;
            let request = match read_login_manager_request(&stream) {
                Ok(LoginManagerRequest::Authenticate(request)) => request,
                Ok(LoginManagerRequest::SystemAction(action)) => {
                    log_event("system-action-requested", system_action_name(action));
                    perform_system_action(action)?;
                    continue;
                }
                Err(error) => {
                    log_event(
                        "authentication-rejected",
                        &format!("reason=protocol error={error}"),
                    );
                    let mut stream = stream;
                    let _ =
                        write_authentication_response(&mut stream, AuthenticationResponse::Failed);
                    continue;
                }
            };
            let Some(session) = sessions
                .iter()
                .find(|session| session.id == request.session)
            else {
                log_event("authentication-rejected", "reason=session-unavailable");
                let mut stream = stream;
                write_authentication_response(&mut stream, AuthenticationResponse::Denied)?;
                continue;
            };
            let mut backend =
                PamBackend::new(PAM_SERVICE, "tty1", &session.id).map_err(io::Error::other)?;
            let login = backend.authenticate(&request.username, &request.password);
            drop(request.password);
            match login {
                Ok(login) => break (session, login, stream),
                Err(error) => {
                    log_authentication_denial(error);
                    let mut stream = stream;
                    write_authentication_response(&mut stream, AuthenticationResponse::Denied)?;
                }
            }
        };

        write_authentication_response(&mut stream, AuthenticationResponse::Accepted)?;
        log_event(
            "authentication-accepted",
            &format!("uid={} session={}", login.identity().uid, session.id),
        );
        drop(stream);
        drop(socket);
        let _ = fs::remove_file(SOCKET_PATH);
        let mut authenticated = spawn_authenticated_session(session, login)?;
        wait_for_authenticated_ready(&mut authenticated)?;
        stop_greeter_worker(greeter)?;
        wait_for_authenticated_session(authenticated)
    }

    struct GreeterWorker {
        pid: i32,
        uid: u32,
        stop: OwnedFd,
    }

    fn spawn_greeter_worker(
        session: &Session,
        mut login: impl ManagedLogin,
    ) -> io::Result<GreeterWorker> {
        let uid = login.identity().uid;
        let mut pipe = [0; 2];
        // SAFETY: pipe receives two initialized descriptors on success.
        if unsafe { libc::pipe2(pipe.as_mut_ptr(), libc::O_CLOEXEC) } != 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: the descriptors were just created and have unique owners.
        let read_stop = unsafe { OwnedFd::from_raw_fd(pipe[0]) };
        // SAFETY: the descriptors were just created and have unique owners.
        let write_stop = unsafe { OwnedFd::from_raw_fd(pipe[1]) };
        let manager_pid = i32::try_from(std::process::id())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid manager PID"))?;
        // SAFETY: OLM is single-threaded and the child exits after explicit cleanup.
        let worker_pid = unsafe { libc::fork() };
        if worker_pid < 0 {
            return Err(io::Error::last_os_error());
        }
        if worker_pid == 0 {
            drop(write_stop);
            // SAFETY: the child must terminate when its manager exits.
            let armed = unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) } == 0
                && unsafe { libc::getppid() } == manager_pid;
            let result = if armed {
                greeter_worker(session, &mut login, read_stop)
            } else {
                Err(io::Error::other("login manager exited"))
            };
            if let Err(error) = &result {
                log_event("greeter-worker-failed", &format!("error={error}"));
            }
            // SAFETY: no manager-side destructors may run in the fork child.
            unsafe { libc::_exit(if result.is_ok() { 0 } else { 1 }) };
        }
        drop(read_stop);
        drop(login);
        Ok(GreeterWorker {
            pid: worker_pid,
            uid,
            stop: write_stop,
        })
    }

    fn greeter_worker(
        session: &Session,
        login: &mut impl ManagedLogin,
        stop: OwnedFd,
    ) -> io::Result<()> {
        use std::io::Read;
        login.open().map_err(io::Error::other)?;
        let mut child = spawn_session(session, login.identity())?;
        let mut byte = [0_u8; 1];
        // The manager closes or writes this pipe only after accepted auth.
        let mut stop = std::fs::File::from(stop);
        let _ = stop.read(&mut byte);
        let _status = terminate_session(&mut child)?;
        login.close().map_err(io::Error::other)?;
        Ok(())
    }

    fn worker_try_wait(pid: i32) -> io::Result<Option<std::process::ExitStatus>> {
        use std::os::unix::process::ExitStatusExt;
        let mut status = 0;
        // SAFETY: pid identifies the direct worker child.
        let waited = unsafe { libc::waitpid(pid, &mut status, libc::WNOHANG) };
        match waited {
            0 => Ok(None),
            value if value == pid => Ok(Some(std::process::ExitStatus::from_raw(status))),
            _ => Err(io::Error::last_os_error()),
        }
    }

    fn stop_greeter_worker(greeter: GreeterWorker) -> io::Result<()> {
        use std::io::Write;
        let mut stop = std::fs::File::from(greeter.stop);
        stop.write_all(&[1])?;
        drop(stop);
        let mut status = 0;
        // SAFETY: greeter.pid identifies the direct worker child.
        if unsafe { libc::waitpid(greeter.pid, &mut status, 0) } != greeter.pid {
            return Err(io::Error::last_os_error());
        }
        (libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0)
            .then_some(())
            .ok_or_else(|| io::Error::other("greeter worker failed during shutdown"))
    }

    struct AuthenticatedWorker {
        pid: i32,
        ready: Option<OwnedFd>,
    }

    fn spawn_authenticated_session(
        session: &Session,
        login: impl ManagedLogin,
    ) -> io::Result<AuthenticatedWorker> {
        let mut login = login;
        let mut pipe = [0; 2];
        // SAFETY: pipe receives two initialized descriptors on success.
        if unsafe { libc::pipe2(pipe.as_mut_ptr(), libc::O_CLOEXEC) } != 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: the descriptors were just created and have unique owners.
        let read_ready = unsafe { OwnedFd::from_raw_fd(pipe[0]) };
        // SAFETY: the descriptors were just created and have unique owners.
        let write_ready = unsafe { OwnedFd::from_raw_fd(pipe[1]) };
        let manager_pid = i32::try_from(std::process::id())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid manager PID"))?;
        // SAFETY: OLM is single-threaded. The child becomes the dedicated PAM
        // and logind session leader and exits without returning to the manager
        // loop; the parent only waits for that worker.
        let worker_pid = unsafe { libc::fork() };
        if worker_pid < 0 {
            return Err(io::Error::last_os_error());
        }
        if worker_pid == 0 {
            drop(read_ready);
            // SAFETY: the child has a single manager parent and must not outlive it.
            let armed = unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) } == 0
                && unsafe { libc::getppid() } == manager_pid;
            if !armed {
                // SAFETY: no parent-side destructors may run in the fork child.
                unsafe { libc::_exit(1) };
            }
            let result = session_worker(session, &mut login, write_ready);
            if let Err(error) = &result {
                log_event("session-worker-failed", &format!("error={error}"));
            }
            // SAFETY: the PAM worker has completed all explicit cleanup and
            // must not re-enter the root manager loop.
            unsafe { libc::_exit(if result.is_ok() { 0 } else { 1 }) };
        }
        drop(write_ready);

        // The fork child owns its private copy of the PAM handle. Ending the
        // unopened parent copy releases manager-side PAM storage without
        // affecting the child session lifecycle.
        drop(login);

        Ok(AuthenticatedWorker {
            pid: worker_pid,
            ready: Some(read_ready),
        })
    }

    fn wait_for_authenticated_ready(worker: &mut AuthenticatedWorker) -> io::Result<()> {
        use std::io::Read;
        let ready = worker
            .ready
            .take()
            .ok_or_else(|| io::Error::other("session readiness already consumed"))?;
        let mut ready = std::fs::File::from(ready);
        let mut byte = [0_u8; 1];
        ready.read_exact(&mut byte)
    }

    fn wait_for_authenticated_session(worker: AuthenticatedWorker) -> io::Result<()> {
        drop(worker.ready);

        let mut status = 0;
        loop {
            // SAFETY: worker.pid is the direct child created above.
            let waited = unsafe { libc::waitpid(worker.pid, &mut status, 0) };
            if waited == worker.pid {
                break;
            }
            let error = io::Error::last_os_error();
            if error.kind() != io::ErrorKind::Interrupted {
                return Err(error);
            }
        }
        if libc::WIFEXITED(status) && libc::WEXITSTATUS(status) == 0 {
            Ok(())
        } else {
            Err(io::Error::other("authenticated session worker failed"))
        }
    }

    fn session_worker(
        session: &Session,
        login: &mut impl ManagedLogin,
        ready: OwnedFd,
    ) -> io::Result<()> {
        use std::io::Write;
        login.open().map_err(io::Error::other)?;
        let mut broker = spawn_network_broker(login.identity().uid)?;
        let mut child = spawn_session(session, login.identity())?;
        let record = ActiveSession {
            pid: child.id(),
            uid: login.identity().uid,
            start_time: process_start_time(child.id())?,
        };
        write_active_session(Path::new(ACTIVE_SESSION_PATH), &record)?;
        log_event(
            "session-started",
            &format!(
                "pid={} uid={} session={}",
                child.id(),
                record.uid,
                session.id
            ),
        );
        wait_for_session_ready(session, &mut child, login.identity().uid)?;
        let mut ready = std::fs::File::from(ready);
        ready.write_all(&[1])?;
        drop(ready);
        let result = wait_for_session_and_broker(&mut child, &mut broker);
        remove_active_session(Path::new(ACTIVE_SESSION_PATH))?;
        terminate_child(&mut broker);
        if let Err(error) = login.close() {
            log_event(
                "session-cleanup-warning",
                &format!("class=pam error={error}"),
            );
        }
        let status = result?;
        log_event(
            "session-exited",
            &format!("status={}", status.code().unwrap_or(128)),
        );
        Ok(())
    }

    fn wait_for_session_ready(session: &Session, child: &mut Child, uid: u32) -> io::Result<()> {
        if session.id != "outpost" {
            thread::sleep(Duration::from_millis(150));
            return child
                .try_wait()?
                .is_none()
                .then_some(())
                .ok_or_else(|| io::Error::other("selected session exited during startup"));
        }
        let marker = format!("/run/user/{uid}/outpost-overview-ready");
        let _ = fs::remove_file(&marker);
        for _ in 0..100 {
            if child.try_wait()?.is_some() {
                return Err(io::Error::other("Outpost session exited during startup"));
            }
            if Path::new(&marker).is_file() {
                return Ok(());
            }
            thread::sleep(Duration::from_millis(40));
        }
        Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "Outpost session did not become ready",
        ))
    }

    fn bind_socket(uid: u32, gid: u32) -> io::Result<UnixListener> {
        let path = Path::new(SOCKET_PATH);
        let _ = fs::remove_file(path);
        let listener = UnixListener::bind(path)?;
        fs::set_permissions(path, fs::Permissions::from_mode(0o660))?;
        // SAFETY: path is a live NUL-free CString and chown does not retain it.
        let path = std::ffi::CString::new(path.as_os_str().as_encoded_bytes())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "invalid socket path"))?;
        if unsafe { libc::chown(path.as_ptr(), uid, gid) } != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(listener)
    }

    fn greeter_command(sessions: &[Session], default_session: &str) -> Session {
        let catalog = sessions
            .iter()
            .map(|session| format!("{}:{}", session.id, session.name.replace([':', ';'], " ")))
            .collect::<Vec<_>>()
            .join(";");
        Session {
            id: "outpost-greeter".to_owned(),
            name: "Outpost Greeter".to_owned(),
            command: vec![
                "/usr/bin/env".into(),
                "OUTPOST_GREETER_MODE=1".into(),
                format!("OUTPOST_LOGIN_SESSIONS={catalog}").into(),
                format!("OUTPOST_LOGIN_DEFAULT_SESSION={default_session}").into(),
                "/usr/local/bin/outpost-compositor".into(),
            ],
        }
    }

    fn spawn_network_broker(uid: u32) -> io::Result<Child> {
        Command::new("/usr/local/sbin/outpost-network-broker")
            .env("OUTPOST_NETWORK_BROKER_UID", uid.to_string())
            .stdin(Stdio::null())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .spawn()
    }

    fn terminate_child(child: &mut Child) {
        let _ = child.kill();
        let _ = child.wait();
    }

    fn wait_for_session_and_broker(
        session: &mut Child,
        broker: &mut Child,
    ) -> io::Result<std::process::ExitStatus> {
        loop {
            if let Some(status) = session.try_wait()? {
                return Ok(status);
            }
            if let Some(status) = broker.try_wait()? {
                log_event(
                    "child-exited",
                    &format!("child=network-broker status={status}"),
                );
                let _ = terminate_session(session);
                return Err(io::Error::other("network broker exited during session"));
            }
            thread::sleep(Duration::from_millis(100));
        }
    }

    fn configured_default_session(path: &Path, sessions: &[Session]) -> String {
        let configured = trusted_configuration(path).and_then(|contents| {
            contents.lines().find_map(|line| {
                line.trim()
                    .strip_prefix("DefaultSession=")
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(str::to_owned)
            })
        });
        configured
            .filter(|id| sessions.iter().any(|session| &session.id == id))
            .or_else(|| {
                sessions
                    .iter()
                    .find(|session| session.id == "outpost")
                    .map(|session| session.id.clone())
            })
            .unwrap_or_else(|| sessions[0].id.clone())
    }

    fn trusted_configuration(path: &Path) -> Option<String> {
        use std::os::unix::fs::MetadataExt;

        let metadata = fs::metadata(path).ok()?;
        (metadata.is_file() && metadata.uid() == 0 && metadata.mode() & 0o022 == 0)
            .then(|| fs::read_to_string(path).ok())
            .flatten()
    }

    fn log_authentication_denial(error: AuthenticationError) {
        let class = match error {
            AuthenticationError::Denied => "denied",
            AuthenticationError::AccountUnavailable => "account",
            AuthenticationError::SessionUnavailable => "session",
            AuthenticationError::System => "system",
        };
        log_event("authentication-rejected", &format!("class={class}"));
    }

    fn system_action_name(action: SystemAction) -> &'static str {
        match action {
            SystemAction::Restart => "action=restart",
            SystemAction::PowerOff => "action=power-off",
        }
    }

    fn perform_system_action(action: SystemAction) -> io::Result<()> {
        let verb = match action {
            SystemAction::Restart => "reboot",
            SystemAction::PowerOff => "poweroff",
        };
        Command::new("/usr/bin/systemctl")
            .arg(verb)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::inherit())
            .spawn()?;
        Ok(())
    }

    fn log_event(event: &str, fields: &str) {
        eprintln!("olm event={event} {fields}");
    }
}
