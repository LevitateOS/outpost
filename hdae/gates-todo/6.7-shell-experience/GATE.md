# Shell controls, settings, and motion

## Source
Project-owner review on 2026-12-14 identified nonfunctional lower-rail
controls, incomplete Settings coverage, an undersized clock, missing individual
clipboard deletion, and an unimplemented accepted Workspace-to-Overview motion
contract.

## Goal
Make the existing Outpost shell demo-ready: every lower-rail control reports
real system state and performs its advertised action, Settings manages the
essential user-facing choices, clipboard history supports individual removal,
and Workspace/Overview transitions explain navigation without violating the
single-live-framebuffer architecture.

## Approved scope
- Repair click, focus, handoff, dismissal, keyboard, and unavailable-service
  behavior for Clipboard, Audio, Wi-Fi, Battery, Date/Time, and Power popups.
- Apply one compact visual hierarchy and bounded sizing contract across every
  lower-rail popup; Clipboard history must not dominate its peers.
- Replace hard-coded Audio, Wi-Fi, and Battery demonstrations with live Rocky
  system integration and honest unavailable or not-applicable states.
- Keep Clipboard Workspace-local, add deletion of one entry, retain clear-all,
  and update the popup immediately after either action.
- Enlarge the rail date and time, update it while the session runs, and provide
  a useful Date/Time popup.
- Add Logout to the Power popup through the existing confirmed session-action
  path.
- Complete essential Settings for appearance/display, audio, network,
  date/time, keyboard/input, power, application defaults, Workspace behavior,
  notifications, accessibility, privacy, and accurate About information.
- Persist user-owned choices through restart and show root-owned restrictions
  without allowing the user to weaken them.
- Implement the accepted 180 ms Workspace-to-Overview ease-out transform,
  160 ms reverse transform, and 80 ms non-spatial Reduced Motion cross-fade.
- Preserve live Workspace updates, one render path, shared render/hit-test
  geometry, damage-driven idling, and existing performance budgets.
- Add deterministic unit, contract, integration, persistence, unavailable-state,
  animation-geometry, and regression tests plus Rocky QEMU interaction evidence.

## Non-goals
- System health, updates, rollback, safe mode, diagnostics, packaging, or other
  Gate 7 through Gate 7.4 work.
- AI, agent authority, managed-policy enrollment, new portals, or privileged
  resource control.
- General screen remote control, multi-monitor behavior, touch, or a second
  Workspace preview/rendering path.
- A complete replacement for established Rocky system services; Outpost uses
  supported interfaces and represents missing services honestly.

## Completed work
- [x] Audited the lower-rail construction and popup coordination paths.
- [x] Identified Clipboard and Power as real integrations and Audio, Wi-Fi, and
  Battery as hard-coded demonstrations.
- [x] Audited Settings persistence and identified empty Applications/About pages
  plus a demonstration-only Privacy page.
- [x] Reconciled transition research with the already accepted Gate 2 motion
  contract and the compositor's current instantaneous mode switch.
- [x] Confirmed a dedicated branch and pull-request delivery strategy.
- [x] Implemented Workspace-scoped single-entry clipboard deletion, active
  selection clearing, immediate popup refresh, and a path-safe cache test.
- [x] Replaced fixed Audio, Wi-Fi, and Battery examples with bounded live
  Rocky integrations and explicit unavailable or no-hardware states.
- [x] Enlarged the rail clock and made it refresh every 30 seconds.
- [x] Replaced empty Applications/About and demo-only Privacy settings with a
  complete essential inventory, live system pages, and truthful platform data.
- [x] Rebalanced lower-rail popups around a compact 316-pixel utility-panel
  hierarchy with smaller type, grouped headers, natural-height bounded
  Clipboard history, wider text columns, and a secondary clear action.
- [x] Added confirmed Logout through the typed session-action protocol and
  bound it to the compositor's graphical `XDG_SESSION_ID`.

## Remaining work
- [ ] Complete Rocky interaction validation for lower-rail controls and popup
  handoff/dismissal behavior after the refinement.
- [x] Implement the approved essential Settings coverage and persistence.
- [x] Implement Workspace/Overview transitions and Reduced Motion behavior.
- [x] Complete local and Rocky automated verification and retain the evidence.
- [ ] Stop for project-owner Rocky QEMU interaction and visual review.

## Acceptance criteria
- Every lower-rail control opens on the first pointer or keyboard activation,
  keeps focus usable, hands off directly to a peer, dismisses predictably, and
  exposes a styled popup whose contents are live or explicitly unavailable.
- Lower-rail popups share a coherent compact width, spacing, typography, row,
  and action hierarchy; Clipboard uses a bounded scroller rather than growing
  into a disproportionately large window.
- Audio changes the real active output volume and reflects external changes;
  Wi-Fi reflects the real connection and supports the safe user operations in
  its popup; Battery reflects the real power source or says no battery exists.
- Clipboard lists only the current Workspace context, can activate, delete one,
  or clear all entries, and never exposes another Workspace's history.
- Date and time are legible at normal scale, update without restarting the
  shell, and remain correct after date rollover and preference changes.
- Power offers Logout, Restart, and Power Off; Logout uses the same
  explicit confirmation and typed session-action boundary as other
  consequential session actions.
- Every approved Settings page contains meaningful controls or accurate system
  information; no placeholder or demo-only page is presented as complete.
- User-owned settings survive a session restart; externally changed state is
  refreshed; unavailable dependencies fail visibly without breaking the rail.
- Workspace-to-Overview and reverse motion use the accepted durations and
  transform the same live framebuffer; input is either transformed through the
  same geometry or safely withheld until a deterministic target exists.
- Reduced Motion uses an 80 ms cross-fade with no spatial scale or travel.
- Idle state remains damage-driven and prior shell, compositor, Workspace,
  editor, isolation, and persistence regression suites pass.
- The project owner accepts the complete interaction and visual treatment in
  the Rocky Linux 10 AArch64 QEMU session.

## Verification plan
- Shell component tests -> every lower control owns one accessible action and
  popup; peer handoff, dismissal, unavailable states, and clock sizing pass.
- Clipboard contract tests -> selection, one-entry deletion, clear-all,
  Workspace isolation, unknown IDs, and immediate refresh pass.
- System-service adapter tests with controlled fixtures -> Audio, Network,
  Battery, Date/Time, and Power normalize live, absent, stale, and failure
  responses without hard-coded demo values.
- Settings inventory/persistence tests -> every approved page is nonempty,
  commands round-trip through preferences, root restrictions remain
  restrict-only, and restart restoration passes.
- Animation model tests -> endpoints, monotonic easing, accepted durations,
  reverse interruption, input geometry, Reduced Motion, and damage scheduling
  produce the expected deterministic frames.
- `cargo test --manifest-path crates/outpost-shell/Cargo.toml --locked` -> all
  shell tests pass.
- `cargo test --manifest-path crates/outpost-compositor/Cargo.toml --locked` ->
  all compositor tests pass.
- `cargo clippy --manifest-path crates/outpost-shell/Cargo.toml --locked --all-targets -- -D warnings`
  and the matching compositor command -> no warnings.
- `make check-foundation`, `make editor-check`, and the QEMU harness contract ->
  prior accepted capabilities remain intact.
- Rocky QEMU scripted service/persistence/animation probes -> live state,
  actions, restart restoration, absence/failure handling, and frame timing pass.
- Rocky QEMU project-owner journey -> visual and interaction checkpoint is
  explicitly accepted or rejected.

## Evidence
- Repository audit -> Audio, Wi-Fi, and Battery panels contain fixed values;
  Clipboard and confirmed session actions use compositor commands.
- Settings audit -> appearance, scale, zoom, scrolling, Workspace behavior,
  notifications, reduced motion, and high contrast persist; Applications and
  About are empty and Privacy is a microphone example.
- Motion audit -> `design/EXPERIENCE.md` specifies 180 ms in, 160 ms out, and
  80 ms Reduced Motion while `set_view_mode` currently switches immediately.
- `cargo test --manifest-path crates/outpost-shell/Cargo.toml --locked` -> all
  20 shell tests pass after the clipboard deletion UI and command wiring.
- `cargo test --manifest-path crates/outpost-tokens/Cargo.toml --locked` -> all
  18 shared style tests pass.
- `cargo test --manifest-path crates/outpost-shell/Cargo.toml --locked` -> all
  23 shell tests pass, including controlled Audio, Network, and Battery state
  normalization fixtures.
- `cargo clippy --manifest-path crates/outpost-shell/Cargo.toml --locked --all-targets -- -D warnings`
  -> passes with the asynchronous bounded system adapters.
- The same shell tests and strict Clippy pass after the essential Settings
  inventory; the obsolete demonstration-only microphone permission path is
  removed rather than presented as an implemented portal.
- Rocky compositor validation -> all 84 tests pass, including clipboard
  selection/deletion, accepted transition endpoints and durations, Reduced
  Motion cross-fade geometry, and reversal from the visible intermediate
  frame; strict all-target Clippy passes.
- Rocky shell validation -> all 22 tests pass and strict all-target Clippy
  passes; `outpost-session.service` and `outpost-network-broker.service` are
  active with `NRestarts=0` after deployment.
- Retained-VM transition probe -> Workspace 1, Overview, Workspace 2, Overview,
  and a 40 ms interrupted reverse sequence finish deterministically in
  Overview. The capture records 23.608 ms maximum render time, zero frames over
  33 ms, and 8.795 ms maximum input-to-present latency.
- `./tests/check-foundation.sh`, `make architecture-check`, `make editor-check`,
  and `sh tests/check-qemu-harness.sh` -> pass. A combined macOS
  `make runtime-check` reaches the Linux-only Workspace supervisor and stops on
  unavailable `signalfd`, `prctl`, and `pipe2`; the same supervisor builds in
  the deployed Rocky release build.
- `sh tests/check-qemu-harness.sh` -> passes after pinning NetworkManager and
  WirePlumber tools in the prepared Rocky image contract.
- Exact deployed refinement -> 84 compositor, 22 shell, and 18 token/style
  tests pass; strict all-target compositor and shell Clippy pass; the Outpost
  session is active with `NRestarts=0`.
- Exact deployed density correction -> all 22 shell and 18 token/style tests
  plus strict shell Clippy pass; the restarted session remains active with
  `NRestarts=0`.
- Retained-VM logind probe -> the compositor is the leader of a Wayland login
  session, carries its exact `XDG_SESSION_ID`, and Logout fails closed if that
  identity is unavailable rather than targeting an ambient caller session.
- macOS compositor test attempt -> cannot link the Linux compositor because
  `libudev` and `libseat` are unavailable; the new cache deletion test remains
  scheduled for Rocky verification.
- Human popup interaction and visual acceptance: pending.

## Decisions and limitations
- This is Gate 6.7 because it completes the accepted shell and interaction
  foundation before Gate 7 introduces the System Care product model.
- The existing accepted motion contract is authoritative; no new animation
  style is invented in this gate.
- Service integrations must use supported Rocky interfaces with bounded
  timeouts and explicit failure states. Missing hardware is not an error.
- Human visual review is mandatory but does not replace deterministic tests.

## Delivery strategy
- Working branch: `hdae/6.7-shell-experience`
- Intended base: `main`
- Pull request: intended after project-owner authorization
- Planned commits: gate and audited contracts; lower-rail services and popup
  behavior; complete Settings and persistence; Workspace/Overview motion;
  Rocky evidence and checkpoint reconciliation
- Actual commits: `3fa409d` (gate and audited contracts); `244eae0` (clipboard
  deletion); `0583fcf` (live lower-rail services and clock); `65f3258`
  (essential Settings inventory); `7b11ddc` (Workspace/Overview motion and
  Rocky-discovered clipboard ID correction); `f287a59` (compact utility panels
  and Logout UI); `0dfd59c` (session-bound Logout); `51554bc` (rebalanced popup
  density); final evidence commit pending

## Review policy and outcome
Human checkpoint. The agent may implement and iterate through local and Rocky
verification, then must stop for project-owner interaction and visual review.
The gate remains open until every criterion passes and the project owner
explicitly accepts it. Gate 7 does not begin automatically.
