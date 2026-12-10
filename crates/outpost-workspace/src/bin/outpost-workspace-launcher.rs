use std::{env, os::fd::AsRawFd, os::unix::process::CommandExt, process::Command};

use outpost_platform::{RootAccess, WorkspacePolicy};
use outpost_workspace::{clear_close_on_exec, owned_fd_from_argument};

fn main() {
    if let Err(error) = run() {
        eprintln!("outpost-workspace-launcher: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let control = env::var_os("OUTPOST_WORKSPACE_CONTROL_FD")
        .ok_or("missing Workspace control descriptor")?;
    let control = owned_fd_from_argument(&control)?;
    clear_close_on_exec(control.as_raw_fd())?;
    let policy = env::var("OUTPOST_WORKSPACE_POLICY").map_err(|_| "missing Workspace policy")?;
    let policy = WorkspacePolicy::parse(&policy)?;
    apply_process_contract(policy.root_access())?;

    let error = Command::new("outpost-workspace-supervisor")
        .env(
            "OUTPOST_WORKSPACE_CONTROL_FD",
            control.as_raw_fd().to_string(),
        )
        .env("OUTPOST_WORKSPACE_POLICY", policy.canonical())
        .exec();
    Err(error.into())
}

#[cfg(target_os = "linux")]
fn apply_process_contract(root_access: RootAccess) -> Result<(), std::io::Error> {
    // SAFETY: prctl receives the documented integer-only PR_SET_PDEATHSIG contract.
    if unsafe { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL, 0, 0, 0) } < 0 {
        return Err(std::io::Error::last_os_error());
    }
    if root_access == RootAccess::Blocked {
        // SAFETY: PR_SET_NO_NEW_PRIVS accepts arg2=1 and zero for unused arguments.
        if unsafe { libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) } < 0 {
            return Err(std::io::Error::last_os_error());
        }
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn apply_process_contract(_root_access: RootAccess) -> Result<(), std::io::Error> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "Workspace isolation requires Linux",
    ))
}
