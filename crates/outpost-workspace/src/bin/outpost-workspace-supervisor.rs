use std::{
    env,
    io::{self, Write},
    os::unix::net::UnixStream,
    os::{fd::AsRawFd, unix::process::CommandExt},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

use outpost_platform::WorkspacePolicy;
use outpost_workspace::{
    ApplicationLaunch, SupervisorChannel, SupervisorRequest, clear_close_on_exec,
    owned_fd_from_argument, set_close_on_exec,
};

fn main() {
    if let Err(error) = run() {
        eprintln!("outpost-workspace-supervisor: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let control = env::var_os("OUTPOST_WORKSPACE_CONTROL_FD")
        .ok_or("missing Workspace control descriptor")?;
    let control = owned_fd_from_argument(&control)?;
    let channel = SupervisorChannel::from_owned_fd(control);
    let readiness = env::var_os("OUTPOST_WORKSPACE_READY_FD")
        .ok_or("missing Workspace readiness descriptor")?;
    let readiness = owned_fd_from_argument(&readiness)?;
    let mut readiness = UnixStream::from(readiness);
    let policy = env::var("OUTPOST_WORKSPACE_POLICY").map_err(|_| "missing Workspace policy")?;
    let policy = WorkspacePolicy::parse(&policy)?;
    let _network_lease = env::var_os("OUTPOST_WORKSPACE_NETWORK_LEASE_FD")
        .map(|value| {
            let lease = owned_fd_from_argument(&value)?;
            set_close_on_exec(lease.as_raw_fd())?;
            Ok::<UnixStream, Box<dyn std::error::Error>>(UnixStream::from(lease))
        })
        .transpose()?;
    let mut children = Vec::new();
    readiness.write_all(b"ready\n")?;
    drop(readiness);

    loop {
        reap_finished(&mut children)?;
        let received = channel.receive()?;
        match received.request {
            SupervisorRequest::Launch(request) => {
                let wayland_socket = received
                    .wayland_socket
                    .ok_or("launch request omitted its Wayland socket")?;
                clear_close_on_exec(wayland_socket.as_raw_fd())?;
                children.push(spawn_application(
                    policy.workspace().get(),
                    request.application,
                    request.application_scale_percent,
                    wayland_socket.as_raw_fd(),
                )?);
            }
            SupervisorRequest::Shutdown => {
                shutdown_children(&mut children)?;
                return Ok(());
            }
        }
    }
}

fn spawn_application(
    workspace: u32,
    application: ApplicationLaunch,
    application_scale_percent: u16,
    wayland_socket: i32,
) -> io::Result<Child> {
    let mut command = match application {
        ApplicationLaunch::Terminal => {
            let mut command = Command::new("ptyxis");
            command.arg("--standalone");
            command
        }
        ApplicationLaunch::Browser => {
            let profile = format!("/run/user/1000/outpost-firefox-workspace-{workspace}");
            let mut command = Command::new("firefox");
            command.args(["--profile", &profile, "--new-window", "about:blank"]);
            command.env("MOZ_ENABLE_WAYLAND", "1");
            command.env("MOZ_WEBRENDER", "0");
            command
        }
        ApplicationLaunch::Files => {
            let mut command = Command::new("nautilus");
            command.arg("--new-window");
            command
        }
        ApplicationLaunch::TextEditor => Command::new("gnome-text-editor"),
        ApplicationLaunch::Software => Command::new("gnome-software"),
    };
    command
        .env("WAYLAND_SOCKET", wayland_socket.to_string())
        .env("GDK_BACKEND", "wayland")
        .env("GSK_RENDERER", "cairo")
        .env(
            "OUTPOST_APPLICATION_SCALE_PERCENT",
            application_scale_percent.to_string(),
        )
        .env("GTK_USE_PORTAL", "1")
        .env(
            "XDG_DATA_DIRS",
            format!(
                "{}:/usr/local/share:/usr/share",
                outpost_tokens::GTK_THEME_DATA_DIR
            ),
        )
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    command.spawn()
}

fn reap_finished(children: &mut Vec<Child>) -> io::Result<()> {
    let mut index = 0;
    while index < children.len() {
        if children[index].try_wait()?.is_some() {
            let mut child = children.swap_remove(index);
            child.wait()?;
        } else {
            index += 1;
        }
    }
    Ok(())
}

fn shutdown_children(children: &mut Vec<Child>) -> io::Result<()> {
    for child in children.iter() {
        signal_process_group(child.id(), libc::SIGTERM)?;
    }
    let deadline = Instant::now() + Duration::from_secs(2);
    while !children.is_empty() && Instant::now() < deadline {
        reap_finished(children)?;
        if !children.is_empty() {
            thread::sleep(Duration::from_millis(20));
        }
    }
    for child in children.iter() {
        signal_process_group(child.id(), libc::SIGKILL)?;
    }
    for child in children.iter_mut() {
        child.wait()?;
    }
    children.clear();
    Ok(())
}

fn signal_process_group(pid: u32, signal: i32) -> io::Result<()> {
    let pid = i32::try_from(pid).map_err(|_| io::Error::other("process identifier overflow"))?;
    // SAFETY: negative pid targets the child-created process group; signal is fixed by caller.
    if unsafe { libc::kill(-pid, signal) } < 0 {
        let error = io::Error::last_os_error();
        if error.raw_os_error() != Some(libc::ESRCH) {
            return Err(error);
        }
    }
    Ok(())
}
