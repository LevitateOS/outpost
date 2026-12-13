# Gate 6 Workspace isolation contract

Gate 6 gives every Workspace one attributable process tree and one explicit
effective policy. Outpost remains an ordinary user process. It does not use
Bubblewrap and it does not create a systemd service per Workspace. systemd may
supervise the complete Outpost session, while Outpost directly owns one child
Workspace supervisor for each Workspace.

This document is the design, threat-model, and implementation contract. Its
individual enforcement claims require the Rocky evidence recorded by Gate 6.

## Policy ownership and precedence

Outpost is policy-transparent to SELinux. The operating system and the
organization own SELinux users, roles, types, MLS sensitivity levels, MCS
categories, transitions, and labels. Outpost observes and records its inherited
process context; it does not invent categories, change MLS levels, relabel
organizational data, install policy modules at runtime, or synthesize allow
rules from AVC denials. A Workspace is not an MLS classification level.

One Outpost login session operates within its inherited SELinux security
context. Applications launched into its Workspaces inherit that context unless
an administrator-installed policy explicitly defines a transition in a later
approved integration. Strict MLS deployments change clearance through their
existing secure-login or `newrole` workflow, producing a separate session
rather than differently classified Workspaces inside one compositor.

Outpost loads an optional root-owned machine policy before starting any
Workspace supervisor. The file must be a non-symlinked, single-link regular
file owned by root and not writable by group or other users. An existing but
missing-trust, malformed, unsupported, or unsatisfied policy fails the complete
session closed. Absence retains product defaults.

Authority precedence is organization/SELinux policy, local root-owned Outpost
policy, user preference, then defaults. Each higher layer may only remove
authority. Machine policy may disable Workspace profiles, force root blocked,
force networking off, prohibit persistent read-write shares, require SELinux
enforcing mode, or require an installed policy name. It may never force root,
networking, sharing, or another capability on. Users cannot override or mask a
machine restriction.

Clipboard, drag/drop, shares, and future application movement additionally
require compatible effective SELinux security contexts. The current
policy-transparent mode supports one inherited context per Outpost session and
does not implement cross-context transfer.

## User model

The New Workspace dialog presents three profiles and two independent switches:

| Profile | Purpose | Writable state after close | Default |
| --- | --- | --- | --- |
| Host Access | Ordinary host applications and files | Persists normally | Yes |
| Ephemeral | Host-like work whose changes must disappear | Nothing, except explicit read-write shares | No |
| Sandboxed | A private local environment with stronger namespace boundaries | Nothing, except explicit read-write shares | No |

The switches are:

- **Allow root access**, off by default. Host Access with networking on permits
  normal authenticated host elevation. Every network-off profile, plus
  Ephemeral and Sandboxed generally, permits root only inside an unprivileged
  user namespace.
- **Network access**, on by default. Off creates a private network namespace
  with loopback only. Sandboxed with networking on receives outbound Internet
  access but no route to host services, the LAN, or another Workspace.

All profile and switch combinations are valid. The dialog states the effective
result in plain language before creation. Advanced implementation details such
as namespace names, UID maps, and mounts are not presented as user choices.

Ephemeral and Sandboxed Workspaces may receive explicit host-folder shares at
creation or through a later configuration edit. A share is either read-only or
read-write. Read-write is an intentional persistence capability: writes to
that host folder survive after the Workspace closes. No other writable state
from those profiles persists.

Profile, root access, network access, and folder shares form an immutable
runtime configuration. Outpost seals that configuration before the supervisor
starts its first application. Editing any of those choices while a Workspace
is running requires a confirmed stop and restart; Outpost never attempts to
rebuild mounts, UID maps, or network boundaries around live hostile processes.
One-time portal grants remain dynamic because they authorize one brokered
operation and do not mutate the Workspace isolation domain.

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

An authenticated user who intentionally enables Host Access root while keeping
networking on is trusted to exercise host-root authority. Network-off
Workspaces never receive host root. Host kernel compromise and physical attacks
are outside this gate.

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

An unreadable, untrusted, malformed, or unsatisfied root-owned Outpost policy
also prevents the session from starting. SELinux denial is never converted into
an automatic relabel, permissive fallback, generated allow rule, or less
isolated Workspace profile.

## Effective profile boundaries

### Host Access

Host Access uses the user's ordinary host filesystem and session resources. It
still has one supervisor-owned and attributable process tree.

With root access off, the supervisor sets `PR_SET_NO_NEW_PRIVS` before the first
application exec and every descendant inherits it. Gate 6 must also deny
Outpost-controlled privileged broker requests from that tree and remove
ambient, inheritable, and permitted capabilities. `NO_NEW_PRIVS` alone is not
presented as complete privilege isolation.

With root access on and networking on, Outpost adds no elevation restriction.
Standard host authentication and operating-system policy govern `sudo`,
Polkit, and equivalent paths.

Network access off starts the complete tree in an unprivileged user namespace
and a loopback-only network namespace. If root access is also on, UID 0 maps
only to the invoking unprivileged host user. It may administer its private
namespace but cannot read host-root files, use host `sudo`, or join the host
network namespace. This preserves a real air-gap without a privileged daemon
or file-capability helper.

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
isolated kernel path configured by a narrow audited privileged networking
broker. The broker creates and attaches a dedicated veth pair, installs only
the fixed routing and filtering template for the effective Workspace policy,
and returns a lifecycle handle used for cleanup. Filtering denies host
addresses, link-local services, LAN prefixes, and peer Workspace paths by
default, including IPv6 equivalents and DNS paths that would bypass the
boundary.

The broker accepts an authenticated local caller, a validated Workspace
identity, a network-namespace file descriptor, the fixed connectivity mode,
and a cleanup handle. It does not accept commands, scripts, interface names,
arbitrary routes, arbitrary filter expressions, filesystem paths, or a PID to
re-resolve later. It rejects reused identities, unknown modes, namespaces not
owned by the requesting Outpost session, and requests from a root-blocked
Workspace process. Broker loss or partial setup fails Workspace creation and
rolls back every created interface and rule. Network-off Workspaces require no
privileged network setup and retain private loopback only.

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

Removing or changing a share requires a confirmed Workspace stop and restart.
Outpost terminates the complete process tree before rebuilding the mount set,
which guarantees that no hostile process retains an open file descriptor to
the old share. Silent best-effort unmounting and live mount mutation are not
accepted as revocation.

## Portals, clipboard, IPC, and devices

Existing Gate 5 permission requests become enforced capabilities scoped to the
originating Workspace and application identity. `AllowOnce` is consumed by one
successful operation. Denied, unavailable, stale, duplicate, or tampered
requests fail closed.

All Host Access Workspaces share one persistent clipboard and ordinary text and
file drag-and-drop context because they already execute in the same host
security domain. Every Ephemeral or Sandboxed Workspace owns a separate private
clipboard context and never exchanges clipboard or drag-and-drop data with any
other Workspace, including an identically configured disposable Workspace.
Outpost backs each context with history in a durable local cache. The user can
inspect that history and reselect an entry for paste. Host Access entries remain
until the user clears history. Entries originating in an Ephemeral or
Sandboxed Workspace behave the same while that Workspace exists, but Outpost
purges them when the Workspace is removed. Clipboard content never enters the
audit stream. History captures only explicit clipboard copies; selecting text
for the Linux primary selection and middle-click paste are neither captured nor
persisted. Each context retains at most 100 entries, one entry may contain at
most 10 MiB across its advertised representations, and the complete cache is
limited to 250 MiB with oldest entries pruned first. Cache directories are
private to the user, files use mode `0600`, updates are atomic, and disposable
contexts are purged immediately when their Workspace is removed. Encryption at
rest is not required.
Cross-Workspace movement of application windows by drag-and-drop is not
supported. Screencast, remote desktop, camera, microphone, location, removable
devices, host D-Bus services, and Unix sockets are denied across an isolation
boundary unless an explicit capability and broker mediate them. The Wayland
connection does not confer access to unrelated host sockets or devices.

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

## Resource containment

The current supervisor process tree remains the authoritative Workspace
attribution, accounting, and teardown boundary. A direct unprivileged cgroup v2
implementation is not accepted: PAM/logind moves Outpost into a root-owned
session scope, while the user-owned delegated subtree belongs to
`user@1000.service`. Outpost cannot move a launcher between those branches, and
user-systemd transient scopes would recreate the rejected per-Workspace
systemd model.

Even if a user-writable delegated cgroup were arranged, Host Access
applications execute as the same user as Outpost and could move themselves or
rewrite delegated controls. Such a group would not provide reliable lifecycle
or administrator-policy enforcement. CPU, memory, and process limits therefore
remain unlimited and are not accepted from root-owned machine policy.

Tamper-resistant cgroup membership, cleanup, and resource ceilings require a
later narrow privileged mechanism that retains control-file ownership outside
application authority. Outpost will not present best-effort same-user cgroups
as a security boundary.

## Verification contract

Each row below requires a deterministic positive and negative test on Rocky
Linux 10 AArch64 before the gate can pass:

| Area | Required evidence |
| --- | --- |
| Attribution | Fork, double-fork, exec, daemonization, and crash descendants remain owned and are killed on close. |
| Root off | setuid/file-capability exec, ambient capabilities, namespace creation, Polkit, sudo, and Outpost broker paths cannot gain privilege. |
| Host root on | With networking on, normal authenticated host elevation works; with networking off, only namespace root is available and the distinction is visibly stated. |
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

1. **Cgroup lifecycle and administrator-enforced resource ceilings:** logind's
   root-owned session scope prevents direct placement into the user-manager
   subtree, and same-user Host Access applications can escape or rewrite user-
   delegated controls. Reliable membership and limits require a later narrow
   privileged mechanism.
2. **Administrator-defined SELinux transitions:** policy-transparent inherited
   context is the initial contract. Optional named transitions require a later
   explicit design and administrator-installed policy; Outpost never owns MLS
   or MCS allocation.
3. **Agent and managed-policy authority:** capability, audit, off-state,
   enrollment, precedence, recovery, and revocation remain later rounds within
   Gate 6 and cannot inherit ambient Workspace authority.
