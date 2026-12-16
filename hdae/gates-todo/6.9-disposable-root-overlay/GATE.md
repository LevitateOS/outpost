# Disposable real-root overlay correction

## Source
Project-owner correction after Gate 6 Rocky testing on 2026-12-16.

## Goal
Ephemeral and Sandboxed Workspaces start applications as the signed-in user,
optionally permit normal authenticated elevation to real root, and give
Ephemeral a complete disposable writable root filesystem.

## Approved scope
- Start Ephemeral and Sandboxed application trees as the signed-in UID/GID.
- Keep `Allow root access` as an escalation-policy switch rather than an
  automatic identity change.
- With root blocked, clear capabilities and apply `PR_SET_NO_NEW_PRIVS` before
  the first application exec.
- With root allowed, permit the operating system's normal authenticated
  `sudo`/PAM path inside the Workspace.
- Build Ephemeral from the host root as a read-only OverlayFS lower layer with
  tmpfs upper/work layers covering the complete root.
- Discard every unshared Ephemeral filesystem change at teardown; preserve only
  explicit read/write shares.
- Preserve private PID, IPC, UTS, mount, network, device, and process views so
  Workspace root does not administer the host environment.
- Correct user-facing copy, architecture documentation, and deterministic
  namespace/storage tests.

## Non-goals
- Rebooting the host from an Ephemeral Workspace.
- Persisting package or filesystem changes outside explicit read/write shares.
- Granting access to host processes, devices, mounts, kernel administration,
  or host network administration.
- Changing Host Access behavior beyond shared root-policy wording.
- Publishing, merging, or closing a pull request.

## Completed work
- [x] Align the identity, escalation, and persistence contract with the project
  owner.
- [x] Inspect the existing namespace, launcher, broker, and mount boundaries.
- [x] Implement privileged namespace construction with signed-in-user startup.
- [x] Implement the full-root tmpfs OverlayFS for Ephemeral.
- [x] Preserve Sandboxed isolation, explicit shares, and a constrained device
  view.
- [x] Correct creation UI wording and durable architecture documentation.
- [x] Add and run root-blocked, root-enabled, overlay, teardown, DNF, and
  regression tests on Rocky Linux.
- [x] Deploy the exact tested build for the project-owner checkpoint.

## Remaining work
- [ ] Project-owner interaction, security, and persistence checkpoint.

## Acceptance criteria
- Ephemeral and Sandboxed supervisors and applications begin with the signed-in
  UID/GID regardless of the root switch.
- Root blocked reports `NoNewPrivs: 1`, has empty capability sets, and cannot
  use setuid or file-capability escalation.
- Root allowed reports `NoNewPrivs: 0`; a normal authenticated `sudo` reaches
  real UID 0 inside the Workspace.
- Ephemeral permits root to create, replace, and remove representative files
  across `/etc`, `/usr`, `/var`, and the user's home without changing the host
  lower filesystem.
- Closing and recreating Ephemeral removes every unshared probe change.
- Read/write shares persist and read-only shares still reject writes.
- Workspace root cannot see host processes, use unrestricted host devices,
  enter host namespaces, or administer the host network.
- Existing Host Access, Sandboxed networking, clipboard, Files, Search, Editor,
  and Workspace creation tests remain green.

## Verification plan
- Workspace unit tests -> the plan selects signed-in-user startup, no-new-
  privileges only when root is blocked, and full-root overlay only for
  Ephemeral.
- Rocky namespace probe -> exact UID/GID, `NoNewPrivs`, capability, PID, IPC,
  UTS, mount, network, device, and escalation observations match policy.
- Rocky disposable-root probe -> representative root writes and a bounded DNF
  transaction succeed inside Ephemeral, host checksums remain unchanged, and a
  fresh Ephemeral instance contains none of the changes.
- Rocky share probe -> read-only denial, read/write persistence, descriptor
  pinning, and teardown remain correct.
- `cargo test` and strict all-target Clippy for affected crates -> pass.
- Existing repository and QEMU harness checks -> pass.

## Evidence
- `cargo test --manifest-path crates/outpost-workspace/Cargo.toml --locked --lib`
  on macOS -> 22 passed.
- `cargo clippy --manifest-path crates/outpost-workspace/Cargo.toml --locked
  --lib -- -D warnings` -> passed; macOS cannot build the Linux-only compositor
  graph because libudev and libseat are unavailable, so its authoritative
  checks ran in Rocky.
- `sh tests/check-architecture.sh` and `sh tests/check-qemu-harness.sh` ->
  passed.
- Rocky `cargo test --manifest-path crates/outpost-compositor/Cargo.toml
  --locked` -> 91 passed; strict all-target Clippy passed.
- Rocky `cargo test --manifest-path crates/outpost-workspace/Cargo.toml
  --locked` -> 44 tests across library and binaries passed; strict all-target
  Clippy passed.
- Rocky `tests/workspace-namespace-probe.py` through a debug-only root-owned
  mode-4755 launcher -> passed signed-in UID, root-blocked `NoNewPrivs`, real
  UID 0 through `sudo`, private PID/network views, constrained `/dev`,
  Sandboxed read-only root, descriptor-pinned shares, Ephemeral restart
  disposal, and a bounded `dnf install tree` visible only inside the overlay.
- The committed release build was redeployed. `outpost-session.service` is
  `active` with `NRestarts=0`; `/usr/local/bin/outpost-workspace-launcher` is
  root-owned mode 4755.

## Decisions and limitations
- “Root” means real UID 0 reached through normal operating-system
  authentication after the application starts as the signed-in user. It is not
  namespace-mapped root or automatic elevation.
- Root is still enclosed by the Workspace's non-filesystem namespace and
  resource boundaries. OverlayFS disposal alone is not used as process, device,
  network, or kernel isolation.
- A full system upgrade can be tested, but reboot and host bootloader/kernel
  activation are outside this gate.
- SELinux requires the private root mount itself to retain the standard
  `root_t` label; lower system objects keep their existing labels. The Rocky
  probe covers PAM account validation through real `sudo`.

## Delivery strategy
- Working branch: `hdae/6.9-disposable-root-overlay`
- Intended base: `hdae/6.8-workspace-files-search` at `9330247`
- Pull request: intended as a stacked review only if separately authorized
- Planned commits: gate and contract; privileged launcher and overlay runtime;
  UI and documentation; Rocky verification and checkpoint evidence
- Actual commits: `363bf58`, `6214d2d`, `2022e4b`, `7d483f9`, `7918d82`,
  `a540817`, `b4f2eee`, plus the final evidence commit.

## Review policy and outcome
Human checkpoint. Implementation and deterministic Rocky verification pass;
the exact committed build is deployed. The gate remains open for project-owner
interaction, security, and persistence review. Merge and publication remain
separate.
