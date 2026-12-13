# Workspace isolation and policy foundation

## Source
Consolidates legacy Gates 9.44, policy portions of 9.46, and Gates 14 through 17.

## Goal
Implement the high-impact Workspace isolation foundation: three truthful
profiles, sealed root and network controls, disposable storage, explicit
folder sharing, process ownership and cleanup, clipboard isolation, visible
effective policy, and policy-transparent SELinux behavior.

## Approved scope
- Define and implement Workspace supervisors and inherited application policy.
- Create exactly one containerized isolation domain per Workspace; every
  application and descendant process launched there must remain attributable to
  and execute within that domain.
- Define process, filesystem, network, clipboard, persistence, IPC, and
  explicit folder-sharing boundaries for Host Access, Ephemeral, and
  Sandboxed Workspaces.
- Enforce the independent root and network switches, disposable writable
  state, process-tree ownership, prompt reaping, and fail-closed cleanup.
- Expose effective Workspace configuration and metadata-only audit evidence.
- Implement local preferences plus optional root-owned restrict-only machine
  policy with deterministic precedence and fail-closed validation.
- Use only the already approved narrow networking broker and policy-transparent
  Rocky Linux SELinux integration.

## Non-goals
- Ambient compositor, user, shell, or root authority.
- An agent required for ordinary work, administration, or recovery.
- Additional nested or per-application container layers that lack an accepted
  threat-model benefit.
- Application file/media/device portals, camera, microphone, screencast,
  remote-desktop, and removable-device mediation.
- AI agent execution, secret handling, data-egress authority, and agent
  off-state enforcement.
- Central-management enrollment, revocation, and recovery.
- Privileged cgroup membership and CPU, memory, or process ceilings.
- Outpost-created SELinux transitions, MLS/MCS allocation, or login-manager
  integration.
- A fourth guarded or per-file-prompting Workspace profile.
- Broad system-care operations owned by Gate 7.

## Completed work
- [x] Confirm the native process model: Outpost directly owns one child
  supervisor per Workspace; no Bubblewrap or per-Workspace systemd service is
  part of the architecture.
- [x] Confirm the three creation profiles: Host Access, Ephemeral, and
  Sandboxed.
- [x] Confirm that every profile exposes an `Allow root access` switch and that
  a new Workspace defaults to Host Access with root blocked.
- [x] Confirm that Ephemeral persists nothing: closing the Workspace discards
  its complete writable state.
- [x] Confirm root-enabled behavior: Host Access with networking on removes
  Outpost elevation restrictions and permits ordinary authenticated host
  `sudo`/Polkit. Every network-off profile, plus Ephemeral and Sandboxed
  generally, receives root only inside an unprivileged user namespace and
  never on the host.
- [x] Confirm that Sandboxed is also fully disposable: closing the Workspace
  discards its private home overlay and all other writable state.
- [x] Confirm an independent Network Access switch that places the complete
  Workspace process tree into or out of an isolated network namespace.
- [x] Confirm Sandboxed networking: when enabled it provides outbound internet
  while denying host, LAN, and peer-Workspace reachability by default.
- [x] Confirm explicit read-only and read-write host-folder shares for
  Ephemeral and Sandboxed Workspaces.
- [x] Draft the Workspace isolation threat model, process ownership contract,
  profile matrix, share boundary, fail-closed behavior, and deterministic
  verification contract in `docs/GATE-6-ISOLATION.md`.
- [x] Select a narrow audited privileged networking broker using kernel veth
  and fixed filtering rules for isolated outbound connectivity.
- [x] Make isolation-defining runtime configuration immutable: profile, root,
  networking, or folder-share changes require a confirmed Workspace stop and
  restart so the complete process tree is gone before boundaries are rebuilt.
- [x] Implement the first sealed Workspace policy contract with strict
  versioned parsing, Host Access/root-blocked/network-enabled defaults,
  disposable-profile share enforcement, stable share identifiers and mount
  paths, non-UTF-8 path round trips, and ambiguous/duplicate path rejection.
- [x] Add the dedicated launcher/supervisor runtime boundary with an enumerated
  application protocol, `SCM_RIGHTS` transfer of exactly one Wayland socket,
  inherited control descriptor, root-blocked `PR_SET_NO_NEW_PRIVS`, parent
  death handling, child process-group ownership, bounded shutdown, and strict
  protocol rejection.
- [x] Wire the compositor to start and stop one direct child supervisor for
  every active Workspace, pass each application launch through that supervisor,
  transfer only the originating Workspace's private Wayland descriptor, and
  install the launcher/supervisor in the Rocky runtime image. This checkpoint
  does not yet claim namespace or filesystem enforcement.
- [x] Replace immediate Overview creation with a native New Workspace dialog
  containing Host Access, Ephemeral, and Sandboxed profile tiles plus
  independent root and network switches. It defaults to Host Access with root
  blocked and network enabled, persists the selected values, and seals them
  before starting the Workspace supervisor.
- [x] Implement the first real Linux namespace enforcement slice. Disposable
  profiles receive user, mount, PID, IPC, and UTS namespaces; network-off adds
  a private network namespace with loopback; home, `/tmp`, `/var/tmp`,
  `/dev/shm`, and the runtime directory are private tmpfs mounts; root-blocked
  trees drop capabilities and inherit `NO_NEW_PRIVS`; namespace PID 1 is the
  Workspace supervisor. Root-enabled disposable profiles receive only
  namespace root. Broker-dependent combinations fail closed.
- [x] Add a readiness handshake so a launcher or isolation failure is reported
  before the compositor treats the supervisor as running. Publish an atomic
  effective-policy state file and append-only lifecycle audit record outside
  the disposable mount namespace.
- [x] Implement the authenticated outbound-network broker for Sandboxed
  Workspaces. It accepts only a direct launcher child of the active Outpost
  compositor, receives exactly one network-namespace descriptor, derives all
  interface/address/filter names internally, provides NATed outbound IPv4,
  denies host, LAN, local-address, multicast, and non-uplink forwarding, and
  tears the complete network down when the supervisor-held lease closes.
- [x] Implement descriptor-pinned folder shares for disposable Workspaces.
  Share paths are opened with `openat2` without following symlinks before the
  mount namespace is constructed, the mounted inode is checked against the
  pinned descriptor before readiness, read-only shares are recursively
  read-only/noexec/nosuid/nodev, and read-write shares are recursively
  nosuid/nodev.
- [x] Make the undeclared host filesystem view recursively read-only in
  Ephemeral and Sandboxed Workspaces before adding the private writable mounts
  and explicit shares. Root-blocked process trees also prove zero inheritable,
  permitted, effective, and ambient capabilities, denied namespace creation,
  and denied noninteractive sudo; Host Access with root enabled retains normal
  authenticated host sudo behavior.
- [x] Fail closed on privileged network-broker loss. The Workspace supervisor
  terminates its process tree when the broker lease closes, the compositor
  publishes stopped state without restarting the session, and a restarted
  broker removes only exact Outpost-owned stale veth, nftables, and netns
  resources before accepting new work.
- [x] Implement Host Access with root allowed and networking off without a
  privileged helper. The complete tree receives UID 0 only inside an
  unprivileged user namespace plus a loopback-only network namespace; host
  sudo, host-root files, and host-network namespace entry remain unavailable.
- [x] Make the effective Workspace boundary visible from Overview. Hovering a
  live Workspace darkens only that authoritative view and overlays its name,
  profile, truthful host-root or namespace-root state, and network or air-gap
  state without introducing a second preview or hit-test path. The scrim uses
  a restrained 46-percent opacity and an eased 180-millisecond fade in and out;
  Reduced Motion applies the state immediately.
- [x] Turn the hover overlay into a live Workspace status panel. It reports the
  live application-instance count as the supervisor's direct application
  children, every descendant process excluding the supervisor, and CPU and RSS
  memory for that complete workload tree. One shared once-per-second background
  pass updates every active Workspace cache. Hover reads the existing cache;
  background refresh causes no redraw unless a status panel is visible.
- [x] Reap every exited application process promptly while the supervisor is
  idle. `SIGCHLD` is consumed through a close-on-exec signal descriptor in the
  existing blocking event loop; the Workspace PID-namespace init drains
  `waitpid(-1)` so it collects both recorded application roots and orphaned
  descendants such as exited Ptyxis agents. Launched applications restore
  normal child signal delivery before `exec`, and deterministic Linux coverage
  proves the wake, adoption, and reap lifecycle.
- [x] Keep terminal and editor launches functional inside disposable
  Workspaces. Ptyxis receives a narrowly validated Outpost-owned adapter for
  its user-systemd scope wrapper, so its shell starts directly inside the
  existing Workspace process tree without exposing the host user bus. Text
  Editor explicitly requests a new window for every launch.
- [x] Preserve the selected Outpost appearance inside disposable Workspaces.
  The typed launch protocol carries dark or light appearance into the sealed
  boundary, where a disposable GSettings keyfile and GTK stylesheet reproduce
  the supported application theme and square titlebar geometry without mounting
  host configuration or exposing the host user bus.
- [x] Restore Firefox launches in Host Access Workspaces after the supervisor
  migration. The compositor's named Wayland display is passed through the
  supervisor startup contract and published only to Host Access Firefox, while
  the already-owned per-launch Wayland descriptor remains authoritative.
- [x] Make Firefox launches functional and repeatable in disposable Workspaces.
  Each launch receives a separate profile in the Workspace's private runtime,
  its exact application scale and appearance, and its already-owned Wayland
  descriptor. Two Sandboxed launches produce two normal browser windows rather
  than a profile-lock dialog, without exposing the host runtime socket.
- [x] Keep Firefox instances attributable when multiple Workspaces launch the
  browser concurrently. The first Host Access launch in each Workspace uses
  `--new-instance` with that Workspace's stable profile; later launches route
  to that instance. Disposable launches remain independent `--no-remote`
  instances with private profiles.
- [x] Prevent Overview hover motion from changing focus inside the scaled live
  Workspace views. Overview retains its card hover and click geometry but does
  not route pointer events or pointer-focus policy into client surfaces.
- [x] Make Sandboxed `Network on` include usable DNS without exposing private
  network services. The broker derives at most three validated IPv4 resolvers
  from the host configuration and permits only TCP/UDP port 53 to those exact
  destinations before retaining the blanket private-address denials.
- [x] Confirm the clipboard product direction: Outpost supports persistent
  clipboard history, clipboard data may flow only between windows with
  compatible security contexts, cross-Workspace application-window drag/drop
  is unsupported, and audit records metadata but never clipboard content.
- [x] Confirm clipboard lifetime and ordinary drag/drop behavior. Host Access
  history persists in a user-accessible cache until explicitly cleared;
  Ephemeral and Sandboxed entries work identically while their Workspace
  exists and are purged when it is removed. Compatible Workspaces may exchange
  ordinary text and file drag/drop.
- [x] Confirm exact clipboard isolation: all Host Access Workspaces share one
  host clipboard context; every Ephemeral and Sandboxed Workspace owns a
  private context that never exchanges clipboard or drag/drop data with any
  other Workspace, regardless of otherwise matching configuration.
- [x] Confirm clipboard cache bounds and protection: capture only explicit
  clipboard copies (not primary selection), retain at most 100 entries per
  context, limit one entry to 10 MiB and the complete cache to 250 MiB, prune
  oldest-first, use private mode-`0600` atomic storage, and purge disposable
  contexts immediately on Workspace removal. Encryption at rest is not
  required.
- [x] Implement the bounded compositor-owned clipboard cache and context
  switching foundation. Client clipboard selections are copied into the
  current Host Access or private disposable context, restored as a
  compositor-owned selection, persisted atomically, pruned to the accepted
  limits, and purged when a disposable Workspace is removed or a new Outpost
  session begins. Primary selection is not registered or captured.
- [x] Verify the live cross-Workspace clipboard matrix on Rocky. Two Host
  Access Workspaces exchange a copied marker through their shared host
  context; the same marker cannot be pasted into a Sandboxed Workspace, which
  creates an independent private entry. Restart preserves host history and
  removes the disposable context.
- [x] Approve the initial SELinux and root-policy architecture. Outpost is
  policy-transparent: one login session inherits its administrator-defined
  SELinux context, Workspaces are not classification levels, and Outpost never
  allocates MLS/MCS labels, relabels data, installs runtime modules, or creates
  allow rules. Optional root-owned machine policy is immutable to the user and
  may only restrict profiles, root, networking, persistent shares, or required
  SELinux state; it can never grant authority.
- [x] Reject best-effort unprivileged cgroups after a live Rocky topology probe.
  PAM/logind places Outpost in a root-owned session scope, separate from the
  user-manager delegated subtree, and same-user Host Access applications could
  escape or rewrite any user-delegated controls. The supervisor process tree
  remains authoritative; reliable cgroup membership and limits are deferred to
  a later narrow privileged mechanism rather than reintroducing per-Workspace
  systemd units or misrepresenting cosmetic grouping as enforcement.
- [x] Close the Host Access daemonization lifecycle gap. The supervisor is a
  child subreaper, discovers its complete adopted descendant tree through
  `/proc`, and applies bounded TERM/KILL shutdown to processes that create a
  separate session or process group. Deterministic Linux coverage proves a
  daemonized descendant is adopted, terminated, and reaped.
- [x] Expand the hostile closeout probes. Disposable home, temp, shared-memory,
  and runtime mounts are verified as tmpfs and a marker is absent after a new
  launcher instance; folder-share path replacement retains the pinned mount;
  network-on has no IPv6 default route or external IPv6 path; and network-off
  retains IPv4 and IPv6 loopback with no external route.

## Remaining work
- [x] Defer GNOME Software compatibility. Outpost will not depend on GNOME
  components in its final application platform, and exposing host PackageKit
  would violate disposable Workspace isolation. Gate 6 instead owns the
  underlying disposable filesystem and namespace-root capabilities; a future
  Outpost-native software experience can consume those primitives.
- [x] Defer application portals and devices, agent authority, central managed
  policy, privileged cgroup controls, SELinux login transitions, and a guarded
  filesystem profile to separately named follow-up gates.
- [x] Define exact persistence, network, sharing, namespace, and root-enabled
  behavior for each profile.
- [x] Implement the confirmed clipboard cache, isolation, history, reselection,
  clear-history UX, and disposable purge behavior.
- [x] Complete a criterion-by-criterion audit of the reduced Gate 6 scope.
- [x] Add and run the missing negative, hostile, restart, tamper, and cleanup
  probes required by that audit.
- [x] Clean up New Workspace creation so the main dialog owns profile and the
  root switch only. Host Access always uses normal host networking. Ephemeral
  and Sandboxed expose a dedicated isolation subdialog containing Network
  Access and explicit read-only/read-write folder shares with separate host
  source and Workspace destination paths; those choices are sealed into the
  Workspace policy before startup.
- [x] Present the reduced Gate 6 Rocky QEMU demonstration for project-owner
  review. The project owner accepted the demonstrated profile, root, network,
  folder-sharing, clipboard, persistence, and teardown behavior on 2026-12-12.

## Acceptance criteria
- Every application and subprocess inherits one attributable effective
  Workspace policy.
- Every application and descendant process runs in exactly one Workspace
  isolation domain; undeclared cross-Workspace process, filesystem, network,
  IPC, clipboard, persistence, or sharing access fails closed.
- Invalid, missing, conflicting, expired, revoked, or tampered authority fails safely.
- Existing organization SELinux policy remains authoritative. Root-owned
  Outpost policy can only restrict user choices, and an untrusted, malformed,
  or unsatisfied policy fails closed without relabeling or permissive fallback.
- Host Access, Ephemeral, and Sandboxed behavior matches the sealed profile,
  root, network, and share configuration shown to the user.
- Clipboard content flows only through the accepted host or private disposable
  context, persists or purges according to that context, and never enters the
  audit stream.
- No component receives ambient root, shell, compositor, or cross-Workspace authority.
- Restart, revocation, teardown, and recovery preserve policy and audit
  integrity and do not retain disposable writable state.

## Verification plan
- Threat-model and effective-policy matrices -> complete and deterministic.
- Machine-policy ownership, symlink, hard-link, writable-file, malformed-input,
  restrict-only precedence, SELinux enforcing, and policy-name tests -> exact
  acceptance or fail-closed denial.
- Process/filesystem/network/clipboard probes -> allowed and denied cases exact.
- Process-tree and container attribution -> every launched process belongs to
  its originating Workspace and no undeclared cross-Workspace access succeeds.
- Policy tamper/restart/reconnect suite -> effective state and audit remain
  correct and disposable state does not return.
- Human review -> the three profiles and their root, network, sharing,
  clipboard, and persistence consequences are understandable.
- New Workspace dialog tests -> Host Access has no isolation subdialog or
  network control; disposable profiles expose network and validated folder
  share controls, and the resulting sealed policy contains the selected
  shares and access modes.
- Runnable QEMU demonstration -> project owner can launch terminal/browser
  processes in separate Workspaces, observe isolation and effective policy,
  exercise explicit sharing, deny cross-Workspace access, and verify teardown.

### Reduced-scope closeout audit

| Acceptance criterion | Deterministic evidence | Status |
| --- | --- | --- |
| Attributable effective policy | Sealed policy contract tests, exact state file, metadata audit, supervisor protocol enumeration | Passed |
| One Workspace isolation domain and denied undeclared access | Rocky namespace, network, folder-share, clipboard-context, and daemonized-descendant probes | Passed |
| Invalid or tampered authority fails closed | Strict policy parsers, trusted-file checks, unauthorized broker denial, broker-loss teardown | Passed |
| Organization SELinux policy remains authoritative | Targeted-enforcing inherited-context and restrict-only machine-policy probes | Passed |
| Profiles and switches match visible configuration | Creation-state tests plus Rocky effective-policy and namespace matrices | Passed |
| Clipboard context, persistence, purge, and content-free audit | Cache tests and live Host Access/Sandboxed clipboard matrix | Passed |
| No ambient Outpost privilege | Enumerated launch protocol, descriptor count checks, broker peer/ancestry authentication, root-blocked namespace probes | Passed |
| Restart and teardown preserve boundaries | Disposable restart marker, child subreaper shutdown, broker restart/stale cleanup, clipboard restart purge | Passed |
| Human product/security demonstration | Project-owner Rocky QEMU review | Pending |

## Evidence
- Reduced-scope Rocky closeout -> 12 Workspace library tests, one Ptyxis adapter
  test, and 11 supervisor tests pass; strict all-target Workspace Clippy passes.
  The supervisor test daemonizes a process into a separate session and proves
  bounded shutdown removes it. `workspace-namespace-probe.py` passes with all
  private writable paths on tmpfs and Ephemeral/Sandboxed restart markers
  absent. `workspace-share-probe.sh` passes read-only/read-write flags,
  persistence, symlink rejection, and post-start source-path replacement while
  retaining the pinned inode. `workspace-network-probe.sh` passes outbound
  IPv4/DNS, private-destination denial, absent external IPv6, loopback-only
  network-off behavior, unauthorized-client denial, broker-loss teardown, and
  exact stale network cleanup. The rebuilt supervisor matches the installed
  binary hash; session and broker services are active with `NRestarts=0`.
- Rocky cgroup feasibility probe -> `outpost-session.service` reports
  `/system.slice/outpost-session.service`, but PAM/logind moves the compositor
  into root-owned `/user.slice/user-1000.slice/session-753.scope` with no
  delegated controllers. The user-owned delegated subtree is instead
  `user@1000.service`. Direct cross-branch migration is unavailable to the
  ordinary Outpost process; making controls user-writable would also let Host
  Access applications alter or escape them. No cgroup code was added.
- Policy-transparent machine-policy slice -> 16 platform library tests and two
  extension-control tests pass locally with strict all-target Clippy. The
  parser is closed and versioned; precedence tests prove it can force root and
  network off but cannot grant authority; ownership tests reject writable,
  symlinked, and multiply linked policy files; SELinux discovery preserves the
  inherited context rather than constructing a new one. A Rocky AArch64
  release build succeeds. With targeted SELinux enforcing, the live Workspace
  state records the exact inherited
  `unconfined_u:unconfined_r:unconfined_t:s0-s0:c0.c1023` context. A temporary
  root-owned policy forces an existing network-enabled preference off. Making
  that policy mode `0666` or requiring unavailable policy `mls` stops the
  session closed; restoring trust or removing the optional policy recovers the
  session with `NRestarts=0`. The temporary policy was removed after the probe.
- Empty-startup QEMU regression -> a fresh Rocky `make qemu-test` run publishes
  `1 live Workspace framebuffers`, reaches the persistent human-review wait,
  and remains active at `NRestarts=0`. All 71 compositor tests, strict
  all-target Clippy, the QEMU harness contract, formatting, and diff checks
  pass. Readiness no longer depends on removed demo clients or mutable
  Workspace/window counts; timeout diagnostics now distinguish a running VM
  that the harness is about to stop from an actual QEMU exit.
- Design checkpoint draft: `docs/GATE-6-ISOLATION.md` records the confirmed
  product model without claiming implementation. It identifies the isolated
  outbound-network mechanism, share revocation semantics, clipboard transfer
  UX, resource/SELinux rules, and later agent/managed-policy authority as
  decisions that still require approval or fresh Rocky probes.
- Repository contract validation after the draft: `./tests/check-foundation.sh`
  reports `Outpost foundation passed`; `make architecture-check` passes all six
  architecture-model tests, doc-tests, and strict checks.
- Project-owner review selected the kernel veth/filter broker and confirmed
  that isolation-defining configuration is sealed for a running Workspace.
  Share revocation therefore stops the complete process tree before rebuilding
  the mount set; it is never represented as a live best-effort unmount.
- `cargo test --manifest-path crates/outpost-platform/Cargo.toml --locked` ->
  all 11 library policy/platform tests, two extension-control tests, and
  doc-tests pass. `cargo clippy --manifest-path
  crates/outpost-platform/Cargo.toml --locked -- -D warnings` and
  `git diff --check` pass.
- `cargo test --manifest-path crates/outpost-workspace/Cargo.toml --locked
  --offline` -> all four runtime protocol and descriptor-transfer tests pass;
  both launcher/supervisor binaries and doc-tests build. Strict Clippy passes.
- Fresh Rocky QEMU verification -> 62 compositor, 18 shell, 18 core runtime,
  16 token, 11 platform, four Workspace runtime, and supporting prototype tests
  pass; strict Linux Clippy and optimized AArch64 builds pass. The launcher and
  supervisor install successfully. The final direct-session launch was not
  repeated because the retained shared review VM already owned host port 2222;
  no running VM was terminated as part of this checkpoint.
- Retained Rocky review VM -> the native creation dialog adds one compositor
  regression, bringing the suite to 63 passing tests; strict compositor Clippy
  passes on Rocky.
- Real Rocky namespace probe -> Host Access/root-blocked inherits
  `NoNewPrivs: 1` without changing host PID/network namespaces. Ephemeral
  root-blocked/network-off becomes PID 1 under distinct PID/network namespaces,
  uses its Workspace hostname and private tmpfs home/temp mounts, and retains
  `NoNewPrivs: 1`. Sandboxed root-enabled/network-off becomes namespace UID 0
  under the same disposable boundaries without gaining host root. The complete
  runtime contract and strict Linux Clippy pass.
- Retained Rocky network probe -> the fixed broker service starts with its
  bounded capability set; an unauthorized same-user client is denied;
  Sandboxed/root-blocked/network-enabled Workspace 1 receives a private veth,
  default route, and successful outbound IPv4 while its host gateway and QEMU
  LAN gateway are unreachable. The generated nftables rules contain the
  host-input denial, private/link-local/local destination denials, fixed-uplink
  forwarding, and per-Workspace masquerade. Restoring Host Access closes the
  supervisor lease and removes both the veth and nftables table. The repeatable
  `./tests/workspace-network-probe.sh` procedure passes with the Outpost session
  active at `NRestarts=0`.
- Retained Rocky folder-share probe -> a real Sandboxed/root-blocked/network-off
  supervisor reaches readiness with explicit host-source and
  Workspace-destination paths for one read-only and one read-write share.
  `findmnt` reports the exact restrictions, a write through the read-only mount
  fails, and mapping a host source directly onto Workspace `/tmp` exposes the
  source marker and persists a Workspace write in the granted host folder. A
  symlink share is rejected before readiness, and source-path replacement after
  startup retains the pinned inode. The repeatable
  `./tests/workspace-share-probe.sh` procedure passes and removes its temporary
  test tree.
- Retained Rocky new-destination probe -> a disposable Workspace builds a
  private tmpfs root from the inherited top-level host paths, creates `/tmp2`
  only inside that root, and mounts the selected read-only host source there.
  The host has no `/tmp2`; the namespace probe, folder-share probe, 12 Workspace
  library tests, 12 Workspace binary tests, and strict all-target Workspace
  Clippy pass after the change.
- Retained Rocky UI share-commit regression -> inspection of the real
  project-owner-created Sandboxed Workspace proved its sealed policy had no
  `share=` entry because Done discarded a complete pending mapping unless Add
  folder was pressed first. Done now validates and commits that mapping through
  the shared helper; incomplete input fails without leaving the isolation
  dialog. The focused compositor test and strict all-target Clippy pass, and
  the rebuilt session and broker remain active at `NRestarts=0`.
- Retained Rocky optional-destination interaction -> leaving the Workspace
  destination blank maps the canonical host folder to the same absolute path;
  an explicit destination remains supported. Tab advances host to destination
  and then leaves text editing, while Shift+Tab returns destination to host.
  The focused compositor test and strict all-target Clippy pass, and both
  deployed services remain active at `NRestarts=0`.
- Retained Rocky share-row and reboot persistence -> Source, optional
  Destination, and pending access share one row; Add folder is centered below;
  every committed mapping has its own Remove button. A controlled active
  Sandboxed Workspace retained active/profile/root/network plus its `/tmp` to
  `/tmp2` read/write share through a full guest reboot. Starting the graphical
  target recreated the identical running sealed policy and `/tmp2` mount. The
  QEMU review path now permits guest reboot instead of exiting under
  `-no-reboot`; the original review preferences were restored afterward. The
  focused compositor tests, strict Clippy, and QEMU harness contract pass.
- Expanded Rocky namespace probe -> Host Access/root-blocked retains its host
  filesystem and namespaces but has `NoNewPrivs: 1`, four zero capability sets,
  denied namespace creation, and denied sudo. Host Access/root-enabled retains
  host namespaces, `NoNewPrivs: 0`, and successful authenticated sudo.
  Ephemeral/root-blocked and Sandboxed/root-enabled both begin with a
  recursively read-only host view plus private writable home/temp mounts;
  undeclared writes fail with `EROFS`. Root-blocked namespace creation is
  denied while namespace root remains free to create a nested mount namespace.
  `python3 tests/workspace-namespace-probe.py
  crates/outpost-workspace/target/release/outpost-workspace-launcher` passes.
- Retained Rocky hostile network recovery probe -> killing the active privileged
  broker closes the supervisor-held lease, terminates the Workspace process
  tree, publishes `state=stopped`, and leaves the compositor session active at
  `NRestarts=0`. The broker restarts and removes the exact stale Outpost veth,
  nftables table, and network-namespace mount before accepting new work.
- Retained Rocky namespace-root probes -> Host Access/root-allowed/network-off
  starts as UID 0 with `NoNewPrivs: 0`, maps namespace UID 0 only to host UID
  1000, retains the host mount and PID namespaces, receives distinct user and
  network namespaces, and has only loopback with no route. Host `/root` is not
  readable and both direct and nested attempts to enter the host network
  namespace fail. `python3 tests/workspace-namespace-probe.py
  crates/outpost-workspace/target/release/outpost-workspace-launcher` and
  `./tests/workspace-network-probe.sh` pass in the retained Rocky VM; the
  session remains active without restart.
- Retained Rocky Overview-policy hover -> all 63 compositor tests and strict
  Clippy pass, including exact labels for host root, namespace root, root
  blocked, network on, and air-gapped states. The optimized AArch64 compositor
  with the lighter animated transition is deployed in the retained VM with
  `outpost-session.service` active and `NRestarts=0`.
- Retained Rocky Overview Workspace status -> all 64 compositor tests and
  strict Clippy pass, including deterministic `/proc` parsing, descendant-tree
  membership, logical-CPU normalization, and memory-unit formatting. The
  optimized AArch64 compositor is deployed in the retained VM with
  `outpost-session.service` active and `NRestarts=0`.
- Retained Rocky disposable-application launch regression -> all 15 Workspace
  runtime tests and doc-tests, strict all-target Clippy, the optimized AArch64
  build, QEMU harness contract, and diff checks pass. A live Sandboxed
  Workspace terminal publishes a visible `org.gnome.Ptyxis` window and retains
  the exact supervisor -> Ptyxis -> Ptyxis agent -> Bash descendant tree.
  Launching Text Editor twice creates two distinct visible windows. The
  system-level Outpost session remains active at `NRestarts=0`.
- Retained Rocky disposable-appearance regression -> all 16 Workspace tests,
  64 compositor tests, strict all-target Clippy for both crates, optimized
  AArch64 builds, and diff checks pass. The live Sandboxed config contains
  `color-scheme='prefer-dark'`, `gtk-theme='Outpost'`, Ptyxis and Text Editor
  dark styles, and the shared zero-radius window/header selectors. Two live
  Sandboxed Ptyxis windows retain Bash descendants and the system Outpost
  session remains active at `NRestarts=0`.
- Retained Rocky Host Access browser regression -> all 18 Workspace tests and
  all 64 compositor tests pass, including exact positive and negative
  named-display inheritance checks. Strict all-target Clippy and optimized
  AArch64 builds pass. Two successive Workspace 1 launch requests register two
  visible `Mozilla Firefox` windows using the Workspace profile, and the system
  session remains active at `NRestarts=0`.
- Retained Rocky disposable browser regression -> all 20 Workspace tests and
  doc-tests, strict all-target Clippy, and the optimized AArch64 build pass.
  Two Sandboxed Browser launch requests register two visible `Mozilla Firefox`
  windows from separate private profiles with the selected scale and dark/light
  preference; the system session remains active at `NRestarts=0`.
- Retained Rocky cross-Workspace browser regression -> from a clean session,
  the exact launch sequence Browser in Workspace 1, Browser in Workspace 3,
  then a second Browser in each registers two visible Firefox windows in each
  authoritative Workspace state file. Workspace 1 owns one stable-profile
  Firefox root with two windows; Sandboxed Workspace 3 owns two private-profile
  Firefox roots with one window each. No Workspace switch-back is required,
  and `outpost-session.service` remains active at `NRestarts=0`.
- Retained Rocky Software compatibility probe -> a private Workspace session
  bus plus explicit denial of the host system bus lets GNOME Software acquire
  its bus name, but it maps no window with PackageKit unavailable. Blocking the
  PackageKit plugin does not change that result. The experiment was removed and
  the VM restored to the verified browser build; no dependency, host-bus access,
  or privileged package authority was added.
- Retained Rocky Overview focus regression -> all 65 compositor tests and
  strict all-target Clippy pass, including a direct assertion that only Work
  mode routes pointer motion into Workspace clients. The optimized AArch64
  compositor is deployed with all three configured Workspace shells and both
  active supervisors restored; the system session remains active at
  `NRestarts=0`.
- Retained Rocky Sandboxed DNS regression -> all 23 Workspace library and
  binary tests pass on Linux, including validated, deduplicated, bounded, and
  fail-closed resolver parsing; strict all-target Clippy and the optimized
  AArch64 build pass. In live Sandboxed Workspace 3, `google.com` resolves and
  `https://www.google.com/` returns HTTP/2 200. Its generated nftables chain
  permits only TCP/UDP port 53 to Rocky's configured `10.0.2.3` resolver before
  dropping `10.0.0.0/8`; HTTP to `10.0.2.2` remains denied. The broker and
  session are active with `NRestarts=0`.
- Rocky clipboard-cache foundation -> all 69 compositor tests pass, including
  mode-`0600` atomic round trips, oversized and duplicate-representation
  rejection, 100-entry oldest-first pruning, private-context separation,
  immediate disposable purge, and stale-disposable purge on session restart.
  Strict all-target Clippy and the optimized AArch64 build pass.
- Retained Rocky live clipboard matrix -> a real Ptyxis copy in Host Access
  Workspace 1 produced the compositor-owned host entry. After Workspace 3 was
  temporarily started with Host Access for the positive case, pasting there
  and copying the terminal contents produced a host entry containing the
  unique `hostshare` marker and no disposable context. With Workspace 3
  restored to Sandboxed for the denial case, attempting to paste the unique
  Host Access marker produced no marker in the Sandboxed entry; its copied
  `sandbox` marker existed only under `workspace-3`. Restart retained the host
  entries, removed the disposable directory, restored Workspace 3's sealed
  Sandboxed policy, and left `outpost-session.service` active at
  `NRestarts=0`.

- Retained Rocky integrated-titlebar consistency -> the shared Outpost GTK
  header is 36 pixels with 26-pixel controls, and managed Firefox profiles now
  enable one shared-token `userChrome.css` that gives Firefox's existing
  minimize, maximize/restore, and close controls the same square geometry,
  spacing, border, hover, and active states without compositor decorations.
  Firefox's packaged Adwaita-specific circular inner icon surface is cleared
  while its native symbolic icons remain. Seventeen token, 24 Workspace, and 76
  compositor tests pass in Rocky; strict Clippy passes for all three crates.
  The current checkout is rebuilt and deployed with `outpost-session.service`
  active at `NRestarts=0`; visual acceptance remains the project-owner
  checkpoint.
- Retained Rocky New Workspace configuration -> the main dialog now owns only
  profile selection and `Allow root access`. Host Access forces normal host
  networking and exposes no isolation controls. Ephemeral and Sandboxed open a
  dedicated isolation subdialog with Network Access plus validated absolute
  read-only/read-write folder shares. The chosen shares persist in preferences,
  enter the requested Workspace policy before it is sealed, and are purged when
  a disposable Workspace closes. All 79 compositor tests and strict all-target
  Clippy pass in Rocky. The current checkout is rebuilt and deployed with the
  session and network broker active and `NRestarts=0`. The platform machine-
  policy symlink test passes on the macOS checkout but exposes a pre-existing
  Rocky-specific `O_NOFOLLOW` failure when run directly in the guest; no
  platform source changed in this slice, and that separate security-test issue
  remains recorded rather than being hidden.
- Retained Rocky shared-folder action refinement -> the mapping editor now uses
  a wider centered `Add shared folder` secondary action with an amber outline,
  compact plus badge, and distinct enabled and disabled states. The source,
  optional destination, and access controls remain one configuration row, and
  the filled `Done` action remains visually primary. The focused compositor
  interaction test and strict all-target Clippy pass in a fresh Rocky QEMU VM;
  the rebuilt session is active at `NRestarts=0`, with project-owner visual
  acceptance pending.

## Decisions and limitations
- Design and threat-model approval precede implementation within this gate.
- The initial SELinux mode is policy-transparent. The OS and organization own
  labels and transitions; Outpost only observes the inherited process context
  and evaluates root-owned restrict-only requirements. Differently classified
  Workspaces and split-network/VPN trust domains are explicitly deferred.
- Security claims require fresh Rocky evidence, not inheritance from the legacy project.
- Outpost remains an ordinary unprivileged user process. A dedicated safe
  launcher creates one direct child Workspace supervisor, and that supervisor
  owns and reaps every application and descendant process in the Workspace.
- Workspace isolation uses Linux process and namespace primitives directly.
  Bubblewrap is excluded. systemd supervises only the complete Outpost session,
  not individual Workspaces.
- Disposable Workspaces intentionally do not expose the host user-session bus.
  Ptyxis 47.13 normally wraps each shell with `systemd-run --user --scope`; an
  Outpost-owned executable validates only that exact generated scope shape and
  executes the shell directly inside the already isolated Workspace tree. Host
  Access keeps the ordinary Ptyxis/systemd behavior, and no upstream package is
  patched.
- `Allow root access` off requires the supervisor to set
  `PR_SET_NO_NEW_PRIVS` before launching any application so the irreversible
  restriction is inherited by the complete application tree. The threat model
  must also close privilege paths that `NO_NEW_PRIVS` does not cover, including
  external privileged brokers.
- New Workspace creation defaults to Host Access with `Allow root access` on.
  A root-owned machine policy that prohibits root still forces the switch off
  and locked before the dialog is shown.
  Ephemeral and Sandboxed are explicit user choices.
- Ephemeral owns a temporary writable filesystem view. Closing the Workspace
  discards the complete view; no Ephemeral state is persisted by Outpost.
- Sandboxed creates a local virtual environment with a temporary home overlay
  and private temporary writable paths including `/tmp` and `/var/tmp`.
  Closing the Workspace discards the entire writable environment; Sandboxed
  state is not persisted by Outpost.
- Network Access is configurable only for Ephemeral and Sandboxed Workspaces.
  Off places every process and descendant into an isolated network namespace
  with no host or external network path and only private loopback available.
  It defaults to on. Host Access always uses normal host networking; Allow root
  access remains independent and available for all three profiles.
- Sandboxed Network Access on uses an isolated network path with outbound
  internet only. Host services, the host LAN, and peer Workspaces are denied
  unless a later explicit capability says otherwise.
- Ephemeral and Sandboxed may receive user-selected host-folder shares at
  creation or through an explicit later configuration edit. Read-only and
  read-write are distinct capabilities. A read-write share intentionally
  persists changes in that host folder and is the only exception to the
  disposable Workspace's no-persistence rule; all unshared writable state is
  discarded on close. An edit while running requires a confirmed stop and
  restart before the changed mount set takes effect.
- The profile, root, network, and folder-share configuration is sealed before
  the Workspace supervisor starts applications. It is never mutated around a
  live process tree. One-time portal grants remain separately dynamic because
  they authorize a brokered operation rather than alter the isolation domain.
- Sandboxed outbound networking uses a narrow authenticated privileged broker
  to attach a kernel veth and a fixed routing/filter template to a validated
  network-namespace file descriptor. The broker accepts no arbitrary commands,
  routes, filters, interface names, paths, or PIDs.
- The broker authenticates the launcher in two phases: peer credentials and a
  direct-parent check against the active `outpost-session.service` compositor
  precede authorization; only then may that same connection transfer one
  namespace descriptor. The supervisor owns the close-on-exec lease, so
  applications cannot retain network authority after Workspace teardown.
- Linux does not allow this unprivileged user-namespace configuration to bind
  the pre-opened directory through its `/proc/self/fd` magic path. The launcher
  therefore performs the bind from the sealed canonical path and immediately
  compares the mounted root's device/inode to the descriptor pinned by
  symlink-free `openat2`; mismatch detaches the mount and fails creation before
  any application starts. Subsequent path replacement cannot change the
  already attached mount.
- Direct IP egress, DNS, and broker-crash recovery are verified. The broker
  reads the host resolver configuration itself, rejects loopback, unspecified,
  multicast, broadcast, and non-IPv4 entries, and permits only DNS transport to
  the bounded exact resolver set. Every other private-address service remains
  denied.
- The Host Access browser correction intentionally does not expose the named
  host Wayland socket inside disposable Workspaces. Sandboxed Firefox receives
  the display name only as helper context while the transferred descriptor
  remains its sole compositor authority; separate disposable profiles make
  duplicate launches independent.
- With `Allow root access` on and Network Access on, Host Access adds no
  Outpost-specific elevation restriction: normal host authentication and
  operating-system policy govern `sudo`, Polkit, and equivalent mechanisms.
  Network-off Host Access, Ephemeral, and Sandboxed remove restrictions only
  inside their user namespace; namespace root remains mapped to unprivileged
  host IDs and cannot become host root.

## Delivery strategy
- Working branch: `hdae/6-policy-transparent-selinux`
- Intended base: `main` at merged checkpoint PR #5 commit `986b54f`
- Pull request: authorized by the project owner after accepting the Gate 6
  Rocky QEMU checkpoint; pending URL at closeout commit time
- Planned commits: threat/design; Workspace policy and runtime; clipboard;
  policy-transparent SELinux and restrict-only machine policy; reduced-scope
  closeout evidence
- Actual commits: `398e963`, `2f97251`, `3a5dbc8`, `f0af43d`, `1c3f32f`,
  `6f2df31`, `1237e8d`, `2c4c67e`, `a4e61d2`, `ba14de3`, `5b77029`;
  `cd62f1f`, `d91aeba`, `88a27f8`, `94a4e86`, `e6befc3`, `975070e`,
  `d973779`, `8fb02cd`, `bba9582`, `b002ae7`, `63229ab`, `7f20672`,
  `2a6e4ae`; continuation commits `13ee7e1` through `1228060`; final ledger
  closeout pending this commit

## Review policy and outcome
Passed and accepted by the project owner at the Rocky QEMU security and product
demonstration checkpoint on 2026-12-12. The demonstrated profile, root,
network, folder-sharing, clipboard, persistence, and teardown behavior was
accepted without remaining Gate 6 work. Deferred Gates 6.1 through 6.6 remain
separate and do not reopen or block this gate.
