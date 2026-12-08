# Architecture

## Product boundary

Outpost is a complete Wayland session, not a theme or extension for another
desktop. Rust is the implementation language. Smithay supplies pristine-upstream
Wayland compositor building blocks. GTK 4 through gtk-rs is the first-party
shell toolkit, with libadwaita used only where it conforms to the accepted
design system. Gate 3 selects and pins exact upstream versions, protocols, and
renderer details through evidence on Rocky Linux 10 AArch64/ARM64.

## Core architecture

```text
input devices -> compositor input router -> authoritative Workspace scene
                                             |              |
                                             |              +-> hit testing
                                             +-> renderer -> Workspace framebuffer
                                                                  |       |
                                                                  |       +-> Overview scale
                                                                  +-> Work scale 1:1

native shell <-> versioned shell protocol <-> compositor model
session/policy services ---------------------> typed state commands
Workspace supervisor -> Workspace isolation container -> applications/processes
```

Every Workspace owns one complete ordered scene and one complete live
framebuffer. Wallpaper, rail, client surfaces, popups, overlays, scrims, and
modals enter that scene exactly once. Work and Overview sample the same
framebuffer. While Overview is visible, application changes in every Workspace
remain live in its view; Overview never substitutes a screenshot, cached image,
reconstruction, or independently rendered pseudo-Workspace. Input uses the same
transforms and ordering used to render it.

Every Workspace also owns one containerized isolation domain. Every application
and descendant process launched in that Workspace executes inside that domain.
The compositor, shell, session, and narrow privileged brokers remain outside
application containers. Gate 6 selects the precise namespaces, cgroups, SELinux,
filesystem, network, IPC, device, persistence, and sharing mechanisms from a
human-approved threat model; the implementation may not weaken the one-domain-
per-Workspace invariant.

## Process boundaries

- **Compositor:** Wayland protocols, scene ownership, rendering, outputs, and
  input routing.
- **Shell:** native controls and shell intent through a narrow protocol; it
  does not synthesize Workspace pixels.
- **Session:** component lifecycle and recovery.
- **Workspace supervisor:** creates and owns each Workspace isolation container
  and accounts for every application and descendant process within it.
- **Policy:** effective Workspace/application capability decisions outside the
  render loop.
- **Privileged brokers:** narrow, audited operations only when later gates
  authorize them.

Continuous payloads use appropriate GPU, PipeWire, shared-memory, or Unix
socket paths rather than large ordinary D-Bus messages. D-Bus is reserved for
versioned control operations.

## Invariants

- Exactly one render/preview path exists.
- Overview is always live while visible and samples each Workspace's current
  authoritative framebuffer; no snapshot, screenshot, reconstruction, or stale
  substitute is permitted.
- Exactly one input/hit-test geometry path exists.
- No upstream product patches.
- No hidden Workspace presentation on the visible output.
- No periodic capture or redraw when content is unchanged.
- No global mutable selection shared across Workspaces.
- Every Workspace has one attributable application isolation container, and no
  application or descendant process silently escapes or crosses that boundary.
- No user-facing implementation begins without accepted design evidence.
- No performance claim is accepted without a fixed workload and retained trace.
- No security-sensitive action relies on ambient authority.

The detailed module, simplicity, performance, and test contract is in
[`../docs/ENGINEERING-CONTRACT.md`](../docs/ENGINEERING-CONTRACT.md). The shared
visual architecture is in
[`../docs/DESIGN-SYSTEM.md`](../docs/DESIGN-SYSTEM.md).

## Dependency policy

- Prefer maintained platform libraries with stable public APIs.
- Pin pristine upstream dependencies reproducibly; do not patch, fork, or
  vendor modified copies to change behavior.
- Every dependency records purpose, owner, update path, and removal cost.
- The production graph excludes libraries used only by tests or tooling.
- A new dependency must remove more complexity than it introduces.

## Open decisions

- Exact upstream Smithay version and supported protocol set.
- Renderer backend and software-rendering fallback.
- Stable shell protocol schema.
- Exact Workspace container implementation and explicit sharing mechanism.
- Process and package decomposition within the confirmed boundaries.
- Quantitative ARM64 QEMU budgets; hardware budgets follow in Gate 8.
- Multi-monitor model after the single-output core passes.

Exact dependency, protocol, renderer, shell-contract, and QEMU-budget decisions
belong to Gate 3. Workspace-container and sharing decisions belong to Gate 6;
hardware budgets and multi-monitor return to Gate 8. None may be selected
silently during implementation.
