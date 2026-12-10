# Gate 6 Workspace isolation contract

Gate 6 gives every Workspace one attributable process tree and one explicit
effective policy. Outpost remains an ordinary user process. It does not use
Bubblewrap and it does not create a systemd service per Workspace. systemd may
supervise the complete Outpost session, while Outpost directly owns one child
Workspace supervisor for each Workspace.

This document is a design and threat-model checkpoint. It does not claim that
the isolation described here is implemented.

## User model

The New Workspace dialog presents three profiles and two independent switches:

| Profile | Purpose | Writable state after close | Default |
| --- | --- | --- | --- |
| Host Access | Ordinary host applications and files | Persists normally | Yes |
| Ephemeral | Host-like work whose changes must disappear | Nothing, except explicit read-write shares | No |
| Sandboxed | A private local environment with stronger namespace boundaries | Nothing, except explicit read-write shares | No |

The switches are:

- **Allow root access**, off by default. With Host Access this controls access
  to normal authenticated host elevation. With Ephemeral and Sandboxed it
  controls root only inside an unprivileged user namespace.
- **Network access**, on by default. Off creates a private network namespace
  with loopback only. Sandboxed with networking on receives outbound Internet
  access but no route to host services, the LAN, or another Workspace.

All profile and switch combinations are valid. The dialog states the effective
result in plain language before creation. Advanced implementation details such
as namespace names, UID maps, and mounts are not presented as user choices.

Ephemeral and Sandboxed Workspaces may receive explicit host-folder shares at
creation or later. A share is either read-only or read-write. Read-write is an
intentional persistence capability: writes to that host folder survive after
the Workspace closes. No other writable state from those profiles persists.

## Process ownership and lifecycle

```text
systemd user session
  `- Outpost session
       `- dedicated Workspace launcher
            `- Workspace supervisor
                 |- application
                 |   `- descendants
                 `- application
                     `- descendants
```

The launcher is a small, separately testable executable. It performs the
namespace and process setup that cannot safely occur after `fork` in the
multithreaded compositor, then executes the Workspace supervisor. It accepts a
closed, versioned policy description rather than arbitrary commands, mount
arguments, or environment variables.

The supervisor is the reaper for its Workspace process tree. When a PID
namespace is used it is PID 1 inside that namespace. Outpost tracks the
supervisor with a pidfd and treats loss of that supervisor as loss of the
Workspace runtime. Closing a Workspace first requests an orderly shutdown,
then terminates the complete tracked tree after a bounded grace period. Mounts,
temporary storage, namespace handles, network state, and policy state are
removed only after the process tree is gone.

Applications may be launched only through their Workspace supervisor. The
supervisor supplies the Workspace Wayland socket and other explicitly approved
session endpoints. Reparenting, double-forking, or changing process groups does
not move a descendant out of the Workspace's attribution and cleanup domain.

## Threat model

### Protected assets

- Host files, credentials, devices, services, and authenticated sessions.
- State and processes belonging to another Workspace.
- The compositor, shell, policy service, launcher, supervisor, and audit trail.
- The truth of the profile and switch state shown to the user.
- The guarantee that disposable Workspace state is gone after close.

### Adversaries

- A compromised or intentionally hostile application running in a Workspace.
- A descendant process attempting to escape attribution or survive closure.
- Malformed launch, policy, share, portal, or broker requests.
- A local process attempting to impersonate a Workspace application or reuse a
  stale grant.
- Corrupt, missing, conflicting, expired, or managed policy input.

An authenticated user who intentionally enables Host Access root is trusted to
exercise host-root authority. Host kernel compromise and physical attacks are
outside this gate.

### Trust boundaries

- The compositor and shell are outside every application isolation domain.
- The policy service computes effective policy but performs no ambient root
  operation.
- The launcher may create unprivileged namespaces and apply irreversible
  restrictions. It has no general shell or arbitrary-mount interface.
- A privileged broker is permitted only for an operation that cannot be done
  unprivileged, after its exact request schema and denial behavior are approved.
- Portal and share grants are capabilities scoped to one Workspace and one
  declared operation or resource. A UI decision is not itself enforcement.

### Required fail-closed behavior

Unknown policy versions, malformed UID maps, failed namespace creation, failed
mounts, unavailable enforcement, invalid shares, and broker or policy-service
loss prevent the Workspace from starting. Outpost must never silently replace
an Ephemeral or Sandboxed Workspace with Host Access.

## Effective profile boundaries

### Host Access

Host Access uses the user's ordinary host filesystem and session resources. It
still has one supervisor-owned and attributable process tree.

With root access off, the supervisor sets `PR_SET_NO_NEW_PRIVS` before the first
application exec and every descendant inherits it. Gate 6 must also deny
Outpost-controlled privileged broker requests from that tree and remove
ambient, inheritable, and permitted capabilities. `NO_NEW_PRIVS` alone is not
presented as complete privilege isolation.

With root access on, Outpost adds no elevation restriction. Standard host
authentication and operating-system policy govern `sudo`, Polkit, and
equivalent paths.

Network access off starts the complete tree in a loopback-only network
namespace. If host root is also allowed, this is an initial environment rather
than a guarantee against that root process deliberately joining or configuring
another network namespace.

### Ephemeral

Ephemeral provides a disposable writable view while retaining explicitly
approved host visibility. Its filesystem construction must make every writable
path temporary, not merely the home directory. The host view exposed beneath
the temporary layer is read-only unless a path is an explicit read-write share.

Ephemeral uses an unprivileged user namespace so optional namespace root never
maps to host root. Root off additionally applies the irreversible restrictions
and broker denials described above. Closing the Workspace destroys its entire
upper/writable state.

The exact minimal namespace set beyond user, mount, and optional network
namespaces is part of the implementation checkpoint and must be justified by a
probe rather than copied from the Sandboxed profile.

### Sandboxed

Sandboxed uses unprivileged user, mount, PID, IPC, and UTS namespaces, plus a
network namespace according to the Network Access switch. It has a private
process view, private IPC, private temporary home, private `/tmp` and
`/var/tmp`, a constrained device view, a fresh `/proc`, and no undeclared host
filesystem write path.

Namespace root maps only to unprivileged host IDs. Root on removes restrictions
inside that domain but does not grant host capabilities or access to the host
root identity. Root off applies `NO_NEW_PRIVS`, removes capabilities, denies
privileged broker operations, and prevents creation or joining of additional
namespaces except through an explicitly approved capability.

With networking on, the sandbox receives outbound connectivity through an
isolated path. Filtering denies host addresses, link-local services, LAN
prefixes, and peer Workspace paths by default, including IPv6 equivalents and
DNS paths that would bypass the boundary. The exact networking mechanism is an
open design decision because routed veth/NAT normally requires privileged host
configuration while user-mode networking adds a maintained runtime dependency.

## Folder shares

A folder share capability contains:

- a stable grant identifier;
- the granting user and originating Workspace;
- a canonical host path resolved without following a later attacker-controlled
  path substitution;
- the fixed mount destination inside the Workspace;
- read-only or read-write access;
- creation and revocation state; and
- an audit record that never includes file contents or secrets.

The launcher receives already validated file descriptors or equivalent
race-safe references, not a path string to resolve inside the isolated process.
Read-only shares are mounted with read-only, nosuid, nodev, and noexec defaults;
any exception is a separate explicit capability. Read-write shares remain
nosuid and nodev and are visually identified as persistent host writes.

Removing a share must not claim to revoke access while a hostile process still
holds an open file descriptor. The final UX must choose between terminating the
Workspace for immediate revocation or marking the change for the next
Workspace start. Silent best-effort unmounting is not accepted as revocation.

## Portals, clipboard, IPC, and devices

Existing Gate 5 permission requests become enforced capabilities scoped to the
originating Workspace and application identity. `AllowOnce` is consumed by one
successful operation. Denied, unavailable, stale, duplicate, or tampered
requests fail closed.

Clipboard, drag-and-drop, screencast, remote desktop, camera, microphone,
location, removable devices, host D-Bus services, and Unix sockets are denied
across an isolation boundary unless an explicit capability and broker mediate
them. The Wayland connection does not confer access to unrelated host sockets
or devices.

## Audit and recovery

The audit stream records Workspace creation, effective profile and switches,
launch attribution, grants, revocations, broker decisions, policy source,
cleanup result, and enforcement failures. It records metadata needed to explain
authority without recording clipboard contents, file contents, credentials, or
environment secrets.

An unexpected Outpost or supervisor exit triggers recovery cleanup from
retained runtime handles. No disposable Workspace is restored from writable
state after a session restart. If cleanup cannot be proven complete, Outpost
surfaces the failure and refuses to reuse the affected runtime identifiers.

## Verification contract

Each row below requires a deterministic positive and negative test on Rocky
Linux 10 AArch64 before the gate can pass:

| Area | Required evidence |
| --- | --- |
| Attribution | Fork, double-fork, exec, daemonization, and crash descendants remain owned and are killed on close. |
| Root off | setuid/file-capability exec, ambient capabilities, namespace creation, Polkit, sudo, and Outpost broker paths cannot gain privilege. |
| Host root on | Normal authenticated host elevation works and its limitation is visibly stated. |
| Namespace root | UID/GID maps never map namespace root to host root; host files and capabilities remain denied. |
| Ephemeral storage | Writes across home, config, cache, temp, and representative system paths disappear after close and restart. |
| Sandboxed storage | Undeclared host writes fail; private mounts and process/IPC views are exact; all private writes disappear. |
| Shares | RO writes fail; RW changes persist only in the granted folder; path-swap and symlink races fail; revocation matches the approved UX. |
| Network off | IPv4, IPv6, DNS, host, LAN, peer Workspace, and Internet probes fail; private loopback works. |
| Sandboxed network on | Internet and DNS succeed while host, LAN, link-local, metadata, and peer Workspace probes fail. |
| Portals and devices | Only an exact live capability succeeds once; stale, duplicate, denied, unavailable, and cross-Workspace use fails. |
| Tamper and recovery | Invalid policy, launcher crash, supervisor crash, Outpost crash, restart, and cleanup failure preserve fail-closed behavior. |

No test may require a second rendering, preview, or input path. The runnable QEMU
demonstration must display the effective profile and switches, launch hostile
probes inside separate Workspaces, exercise both share modes, close the
Workspaces, and verify cleanup from outside their namespaces.

## Design decisions still requiring approval

1. **Outbound networking mechanism:** a narrow audited privileged networking
   broker using kernel veth/filtering, or an unprivileged user-mode network
   backend with its additional dependency and performance cost.
2. **Share revocation UX:** terminate the Workspace to guarantee immediate
   revocation, or apply removals only to the next Workspace start.
3. **Clipboard and drag-and-drop UX:** the default directionality, lifetime,
   and visible consent for transfers across Workspace boundaries.
4. **Resource controls and SELinux labels:** exact CPU, memory, process-count,
   device, cgroup, and label rules after isolated Rocky probes.
5. **Agent and managed-policy authority:** capability, audit, off-state,
   enrollment, precedence, recovery, and revocation remain later rounds within
   Gate 6 and cannot inherit ambient Workspace authority.
