# Outpost Login Manager

## Source
Project-owner direction on 2026-12-19 after approval of the Outpost Horizon
login mockup.

## Goal
Boot Rocky Linux into a native Outpost Login Manager (OLM), authenticate a
typed local username and password through PAM, allow the user to override the
default Outpost session with another trusted installed Wayland session, and
transition cleanly into a correctly owned graphical login session. OLM is the
only Outpost systemd system service and retains enough evidence to distinguish
OLM, Outpost desktop, guest, kernel, and QEMU failures.

## Approved scope
- Preserve
  [`design/mockups/outpost-login-horizon-approved.png`](../../../design/mockups/outpost-login-horizon-approved.png)
  as the visual reference for the greeter.
- Add one root-owned `outpost-login-manager.service` system unit that owns the
  login lifecycle on the configured virtual terminal.
- Remove `outpost-session.service` and `outpost-network-broker.service`; no
  other `outpost-*.service` system unit may remain enabled or installed.
- Run the graphical greeter as a dedicated unprivileged `outpost-greeter`
  account under an OLM-created PAM/logind session.
- Reuse the existing Outpost compositor, authoritative scene, renderer, input,
  token, and native GTK paths for the greeter; do not create a second desktop
  rendering or hit-testing implementation.
- Present typed Username and Password fields, the four-square Outpost identity,
  the accepted Horizon composition, keyboard navigation, password visibility,
  accessibility, restart, and power controls.
- Authenticate arbitrary eligible local accounts through a dedicated PAM
  service, including account and session management; never implement or inspect
  password hashes directly.
- Enumerate trusted session desktop files from system-owned Wayland session
  directories, default to Outpost, validate every selected executable without
  shell interpolation, and permit an administrator to configure the default.
- Start the selected session with the authenticated user's UID, primary and
  supplementary groups, PAM environment, logind session, runtime directory,
  home, shell environment, and controlling virtual terminal.
- Keep credentials bounded to the greeter-to-OLM authenticated channel, cap
  their size, exclude them from logs, and zero retained secret buffers.
- Move the existing privileged Workspace network-broker lifecycle under OLM so
  it remains available without a second systemd service.
- Animate the four-square mark through credential acceptance and session
  startup, then crossfade from greeter to desktop; reduced motion uses a short
  opacity transition without tile motion.
- Return to a fresh greeter after logout, authentication cancellation, selected
  session exit, compositor failure, or recoverable launch failure.
- Record structured OLM, greeter, authentication-result, session-lifecycle, and
  child-exit diagnostics in the journal without secrets.
- Configure persistent guest journaling and make the QEMU harness retain guest
  journals, serial output, QEMU output, and exit status on failure.
- Add deterministic contract, parser, authentication-state, lifecycle,
  security, recovery, deployment, and regression tests plus live Rocky QEMU
  interaction evidence.

## Non-goals
- Remote, biometric, smart-card, passkey, directory-service enrollment, or
  network authentication beyond what the installed PAM stack already supports.
- A graphical account chooser, avatars, password reset, account creation, or
  automatic login.
- Executing arbitrary user-entered session commands or trusting per-user
  session desktop files.
- Replacing systemd-logind, PAM, standard Rocky system services, or the
  operating system's authorization policy.
- Reactivating deferred SELinux transition Gate 6.5 or inventing Outpost-owned
  SELinux labels.
- Multi-seat or multi-display login management in this single-output gate.
- Pushing, opening, merging, or closing a pull request without separate
  authorization.

## Completed work
- [x] Confirm typed username/password login rather than a graphical user list.
- [x] Confirm Outpost as the default with a user-selectable session override.
- [x] Confirm OLM as the sole Outpost systemd system service.
- [x] Approve the Outpost Horizon visual direction and four-square identity.
- [x] Inspect the current direct-session, PAM/logind, QEMU, network-broker, and
  recovery topology.
- [x] Create the dedicated branch from verified `main`.
- [x] Confirm the complete gate scope, criteria, and checkpoint map through the
  project owner's instruction to continue this goal until completion and stop
  at the final live-VM human checkpoint.
- [x] Add bounded credential framing, redacted secret storage, trusted session
  parsing, and the login lifecycle state contract with deterministic tests.
- [x] Add the host-testable authentication lifecycle seam and Linux libpam
  adapter for authentication, account checks, credentials, session ownership,
  PAM environment capture, deterministic closure, and generic denial messages.
- [x] Add the root OLM supervisor, bounded greeter protocol, trusted session
  catalog, authenticated-user environment and privilege drop, active-session
  record, and deterministic child cleanup.
- [x] Add the dedicated unprivileged greeter account, PAM policies, native
  Horizon greeter, four-square identity, keyboard behavior, accessibility, and
  reduced-motion transition.
- [x] Replace the temporary session and network-broker units with the sole
  hardened OLM unit and supervise the broker as an OLM child.
- [x] Implement PAM/logind greeter and user sessions, trusted session override,
  logout/crash return, restart/power requests, and persistent diagnostics.
- [x] Migrate the Rocky deployment and QEMU harness to OLM, persistent
  journald, retained failure evidence, and graphical boot.
- [x] Run host and Rocky tests, authentication and account-denial matrices,
  session override, logout, OLM/session failure injection, live reboot, and
  exact-build deployment checks.
- [x] Correct the live-discovered DRM/PAM handoff regression, coordinate an
  opaque dark-teal greeter fade with the authenticated desktop fade-in, and
  add deterministic Escape cancellation.
- [x] Remove session descendants after normal compositor exit and after OLM
  crash recovery, with bounded process-group cleanup and retained runtime
  evidence across automatic service restarts.
- [x] Deploy the exact final committed build to the current VM and retain it at
  the approved Horizon greeter for final project-owner review.
- [x] Correct the live greeter to match the approved Horizon reference's exact
  full-wallpaper, unboxed-form, outlined-mark, clock/date, footer, typography,
  spacing, control, and two-column composition.
- [x] Remove the focused-entry amber glow while retaining the approved thin
  underline, and smooth the coordinated greeter-to-desktop fade-through-dark
  handoff with matched easing and duration.

## Remaining work
- [x] Project owner accepted the live login manager, focus refinement,
  transition, test credential, and retained evidence on 2026-12-20.

## Acceptance criteria
- A fresh Rocky boot reaches the native Horizon greeter without starting an
  Outpost desktop session first.
- `systemctl list-unit-files 'outpost-*.service'` contains exactly
  `outpost-login-manager.service`; it is active with no restart loop. Standard
  non-Outpost Rocky services are unaffected.
- The greeter process and its compositor run as the dedicated unprivileged
  greeter account, while only OLM retains the narrow root lifecycle boundary.
- A valid local username/password creates a PAM- and logind-owned graphical
  session whose compositor, shell, applications, home, runtime directory,
  primary group, and supplementary groups match that authenticated user.
- Invalid credentials, unknown users, locked or expired accounts, unavailable
  sessions, malformed session files, and failed PAM session setup are denied
  with a consistent user-facing failure that does not disclose whether an
  account exists.
- Authentication input is length-bounded, never written to the journal or
  process arguments, and secret buffers are cleared after every attempt.
- Outpost is selected by default; choosing another trusted installed Wayland
  session launches only the validated system-owned desktop entry without shell
  interpretation. An untrusted or per-user entry cannot be selected.
- Successful authentication performs the accepted four-tile transition and
  crossfade into the actual desktop with no visible console, competing greeter,
  stale frame, or flash of an unrelated session. Reduced motion avoids tile
  movement.
- Logout returns to a cleared greeter. Forced greeter, compositor, shell,
  selected-session, and network-broker failures produce bounded recovery and a
  usable greeter rather than a black screen or reboot loop.
- Workspace networking still passes its existing authorization, setup,
  teardown, stale-cleanup, and denial tests with the broker supervised by OLM.
- Accessibility, keyboard-only entry, Tab and reverse-Tab order, Enter submit,
  Escape cancellation, password visibility, restart, and power behavior are
  deterministic and discoverable.
- Journald is persistent in the guest. An injected desktop crash, OLM child
  crash, and forced QEMU termination leave retained service journal, guest
  journal export when reachable, serial log, QEMU log, and exit status that
  identify the last healthy boundary without containing credentials.
- Existing compositor, shell, Workspace isolation, Applications, Files,
  Search, Settings, Editor, window, audio, and performance tests remain green.
- The exact committed build is deployed to the current Rocky VM and its live
  appearance matches the approved Horizon reference closely enough for human
  acceptance.

## Verification plan
- OLM unit and deployment contract test -> exactly one Outpost service is
  installed and enabled; obsolete units are absent.
- Session-catalog tests with controlled `.desktop` fixtures -> only validated
  system-owned Wayland sessions appear, Outpost defaults, configuration
  override works, and no value reaches a shell.
- PAM conversation and state-machine tests with a deterministic test backend ->
  success, retry, cancel, length limits, generic denial, environment, cleanup,
  and secret-zeroing transitions match the contract.
- Rocky PAM matrix with disposable test users -> valid users start with exact
  UID/GID/groups/home/runtime/session ownership; bad, unknown, locked, and
  expired accounts fail without starting a session.
- Process and unit probe -> OLM is root, greeter components use the greeter UID,
  desktop components use the authenticated UID, and no obsolete Outpost unit or
  ambient privileged desktop process exists.
- QEMU input journey -> keyboard and pointer complete login, session selection,
  password visibility, cancel, logout, restart, and power flows.
- Pixel/reference capture and live review -> greeter composition, focus,
  scaling, transition, failure, and reduced-motion states match the approved
  reference and shared design tokens.
- Failure-injection matrix -> greeter, compositor, shell, session command,
  network broker, and OLM-child failures recover to the documented state.
- Logging probe -> injected failures leave persistent, correlated, secret-free
  journal and harness evidence after restart or abnormal QEMU exit.
- Existing repository checks, crate tests, strict all-target Clippy, Rocky
  release builds, Workspace probes, and QEMU performance verification -> pass.

## Evidence
- Repository baseline: `main` and `origin/main` both resolved to `9d4713e`
  before branch creation; only unrelated `.DS_Store` files were untracked.
- Existing deployment inspection -> `run-gate4.sh` installs
  `outpost-session.service` and `outpost-network-broker.service`; the new gate
  must replace both rather than adding a third service.
- Existing harness inspection -> readiness, restart, performance, and network
  probes are coupled to the obsolete session unit and require deliberate OLM
  migration.
- Current-VM baseline on 2026-12-20 -> Rocky 10.3 is reachable; exactly the
  temporary `outpost-session.service` and `outpost-network-broker.service` are
  enabled; compositor/shell run as `outpost`, broker runs as root; PAM 1.6.1,
  systemd/logind 257, and persistent `/var/log/journal` are present;
  `pam-devel` and system Wayland session entries are absent.
- `cargo test --manifest-path crates/outpost-login-manager/Cargo.toml` -> 8 OLM
  protocol, session-catalog, secret-redaction, and lifecycle tests passed.
- `cargo clippy --manifest-path crates/outpost-login-manager/Cargo.toml
  --all-targets -- -D warnings`, `cargo fmt --check`, and `git diff --check` ->
  passed for the initial OLM contract slice.
- Rocky 10.3 `/tmp/outpost-login-manager-src` after installing `pam-devel` ->
  Linux libpam adapter compiled; 10 tests and strict all-target Clippy passed.
- Host final matrix -> OLM 11/11, Greeter 2/2, Tokens 23/23, Shell 41/41,
  Experience 6/6 including the canonical approved pixel comparison,
  Architecture 6/6, Editor contract, QEMU harness contract, strict all-target
  Clippy, formatting, and `git diff main...HEAD --check` passed.
- Rocky final matrix -> OLM 14/14 Linux tests, Greeter 2/2, Workspace 46/46
  library and binary tests, compositor 97/97, Shell 41/41, Architecture 6/6,
  QEMU harness contract, and strict all-target Clippy passed.
- Rocky PAM matrix -> bad password, unknown user, locked user, and expired user
  returned the same bounded `v1 denied` result. A valid user produced a PAM-
  and logind-owned graphical session with UID/GID 1000, `/home/outpost`,
  `/run/user/1000`, Wayland session metadata, and seat0/tty1 ownership.
- Trusted-session probe -> a temporary root-owned system Wayland entry launched
  the validated alternate command; the fixture was removed afterward. Parser
  tests reject malformed, untrusted, per-user, and shell-like entries.
- Lifecycle and failure probes -> logout returned to one cleared greeter;
  killing the OLM main process removed the old user session and active record,
  systemd restarted OLM once, and one usable greeter returned. Child-exit and
  network-broker lifecycle behavior is covered by deterministic OLM and
  Workspace tests.
- Restart and persistence probe -> an OLM restart request was journaled, the VM
  rebooted, previous and current persistent journal boots remained available,
  and `graphical.target` automatically returned to OLM and the Horizon greeter.
- Current VM exact-state probe -> checkout and deployed build are commit
  `52ffd6257a4c9fd3772220fcda38302d2a52b584`; the default target is
  `graphical.target`; `outpost-login-manager.service` is the only installed
  `outpost-*.service`, is active with zero restarts, and its compositor and
  greeter run as `outpost-greeter` while the manager/PAM workers retain the
  root lifecycle boundary.
- Live capture `/private/tmp/olm-final.png` -> native 1280x800 Horizon greeter
  matches the approved dark-teal composition, four-square identity, login
  card, session selector, and restart/power controls. The retained current VM
  is left at this screen for project-owner review.
- Direct QEMU interaction after the initial technical-passage commit exposed a
  real acceptance defect: the original greeter teardown produced an extended
  black interval, and attempts to overlap PAM sessions on tty1 or stage the
  successor on tty2 broke logind/DRM ownership. Those attempts were rejected.
- Corrected Rocky transition matrix -> OLM 14/14, Greeter 2/2, compositor
  99/99, and strict all-target Clippy passed. A 100 ms frame sequence captured
  the native greeter, its opaque `#071315` transition cover, the successor's
  matching render overlay, and the final Overview. Kernel DRM ownership transfer
  still contributes one brief unscanned black frame, but no console, stale
  greeter, competing session, or unrelated desktop is exposed.
- Final post-correction host matrix -> OLM 11/11, Greeter 2/2, Tokens 23/23,
  Shell 41/41, Experience 6/6 with canonical pixel comparison, Architecture
  6/6, QEMU harness contract, strict OLM/Greeter Clippy, formatting, and branch
  diff checks passed. The Editor contract's stale literal expects “ordinary
  switch” while `main` and the implementation both say “ordinary control”; it
  is an independent baseline contract mismatch and no Editor behavior changed
  in this gate.
- Final Rocky matrix from the exact synced tree -> OLM 15/15 including the
  Linux orphan-process regression, Greeter 2/2, compositor 99/99, Workspace
  46/46, Shell 41/41, Tokens 23/23, Architecture 6/6, QEMU harness contract,
  and strict all-target Clippy passed.
- Live Escape probe -> typed username/password input cleared and focus returned
  to Username. Typed greeter login produced UID/GID 1000 compositor and shell
  on seat0/tty1. Normal compositor termination removed its live Workspace
  supervisor and returned to a cleared greeter.
- Live OLM SIGKILL with a running Workspace supervisor -> the automatic restart
  logged `stale-session-cleaned`, removed the old compositor and supervisor,
  removed the active-session record, and returned to one usable greeter.
- Final retained-VM probe at exact source marker `b5dbcae` -> one installed
  `outpost-login-manager.service`, active with zero restarts; no active desktop
  record or Workspace supervisor; root manager/PAM worker; UID/GID 988 greeter
  compositor and UI; no service errors in the final interval. Final capture
  `/private/tmp/olm-final-review.png` has SHA-256
  `47b08b0d3d3975b1161c227d1f86631dc3127320a9a95f83d3b3623a4a33bfb1`.
- Approved-composition correction `5cd54c7` removes the rejected card-era path,
  installs the exact summary wallpaper, and renders the outlined mark, unboxed
  line controls, clock/date, local-authentication status, and bottom actions in
  the accepted two-column geometry. Host Greeter 3/3, strict Clippy, formatting,
  QEMU harness contract, and diff checks passed. Rocky Greeter 3/3, strict
  Clippy, locked release build, installation, and OLM restart passed.
- Live Rocky capture `/private/tmp/olm-horizon-5cd54c7.png` at 1280x800 has
  SHA-256 `d3aba88a2ca8f1fa6ccff3cddd7f5c141872657b402e97532262d952aef9b448`.
  Direct comparison with the approved reference scaled to 1280x800 places the
  mark within 3 pixels, the form within 1 pixel horizontally, and its title
  within 3 pixels vertically; control and button baselines closely align. OLM
  remained active with zero restarts after deployment.
- Post-visual completion audit on the retained Rocky VM -> OLM 15/15, Greeter
  3/3, compositor 99/99, Shell 41/41, Workspace 46/46, tokens 23/23, and
  architecture 6/6 passed; strict all-target Clippy and formatting passed for
  OLM, Greeter, compositor, Shell, and Workspace; architecture and QEMU harness
  contracts passed. The compositor and Workspace checks are Linux-only and were
  run in Rocky rather than misrepresented by their expected macOS dependency
  failures.
- Fresh direct QEMU keyboard journey on the final visual build -> typing the
  disposable local credentials into the GTK fields authenticated through PAM,
  created logind seat0/tty1 session 166, and launched compositor PID 26061 and
  Shell PID 26125 as UID/GID 1000. Ending that compositor removed the active
  record and returned to one UID/GID 988 greeter. OLM remained active with zero
  restarts.
- Final operational audit -> `outpost-login-manager.service` is the only
  installed `outpost-*.service` and is enabled; `/var/log/journal` retains three
  listed boots; the only trusted installed Wayland session is the system-owned
  Outpost entry; the disposable password is absent from the complete OLM
  journal; the retained VM has no active user-session record and one usable
  greeter compositor/UI.
- Focus and transition refinement `0c97e25` -> the focused entry retains its
  two-pixel amber underline with no surrounding amber shadow. Host Greeter 3/3
  and OLM 11/11, formatting, strict Clippy, and diff checks passed. Rocky
  Greeter 3/3, OLM 15/15, compositor 99/99, strict Clippy, and locked release
  builds passed.
- Live Rocky evidence -> `/private/tmp/olm-focus-no-glow.png` shows the focused
  Username field without the rejected glow. The 80 ms sequence under
  `/private/tmp/olm-transition.bcTuPG/` shows the greeter easing into the shared
  `#071315` handoff color and the desktop easing out through six visibly
  progressive frames. DRM ownership transfer still contributes one unscanned
  black frame, but no console, stale greeter, competing session, or unrelated
  desktop appears. The authenticated compositor and Shell ran as UID/GID 1000;
  release and installed binary hashes matched; OLM logged no warnings or test
  password; logout returned to one UID 988 greeter with zero service restarts.
- Test-VM credential correction `8376a88` -> the prepared Rocky base and OLM
  authentication probe now use the documented `outpost` / `outpost` test-only
  login. Shell syntax, the QEMU harness contract, and a direct live GTK greeter
  login passed; logout returned to the retained greeter with zero OLM restarts.

## Decisions and limitations
- “Only systemd service” means the only Outpost-owned system unit. Rocky's
  standard systemd, logind, journald, device, network, and authorization units
  remain normal operating-system dependencies.
- Session override means a trusted installed Wayland session desktop entry,
  never an arbitrary command or per-user executable.
- OLM is a root lifecycle and authentication boundary, not the desktop. The
  greeter and authenticated graphical sessions run under their own accounts.
- OLM reuses the current compositor/render/input path for the greeter and moves
  the existing network broker under the same supervisor. It does not create a
  parallel desktop or weaken Workspace isolation.
- Gate 6.5 remains deferred. OLM records the inherited SELinux session context
  and uses the installed PAM stack without selecting or allocating labels.
- The live visual result and transition quality require project-owner judgment;
  deterministic state, timing, input, and reduced-motion checks remain
  mandatory.
- The legacy `tests/workspace-network-probe.sh` still targets the removed
  temporary systemd units and is not valid under OLM. The same authorization,
  setup, stale-name, teardown, denial, and broker-exit contracts are covered by
  the passing Workspace and OLM suites; a live authenticated-session broker
  failure was not substituted with a misleading legacy-unit probe.
- A live poweroff was intentionally not executed because it would destroy the
  retained review VM. Restart used the same bounded OLM action path and passed;
  deterministic protocol tests cover both actions.
- Full `qemu-verify` was not rerun because the retained review VM owns the
  harness port and the repository foundation check is independently blocked by
  open parallel Gate 5.6 metadata. Fresh Rocky-native component, strict Clippy,
  deployment-contract, architecture, exact-build, reboot, and live lifecycle
  evidence was run instead.

## Delivery strategy
- Working branch: `hdae/6.97-outpost-login-manager`
- Intended base: `main` at `9d4713e`
- Pull request: intended after the gate passes and the project owner separately
  authorizes publication
- Planned commits: gate and accepted design contract; OLM process and protocol;
  PAM/session lifecycle; native greeter and shared identity; sole-service and
  network-broker migration; persistent logging and QEMU diagnostics; Rocky
  verification and checkpoint evidence
- Actual commits: `35e0bf9` gate and approved design; `1932961` protocol and
  session contracts; `125afdf` PAM lifecycle; `c613daa` native greeter and
  supervision; `b009e4c` Rocky harness migration; `d7cc949` through `52ffd62`
  bounded recovery, security, PAM/logind, transition, deployment, and boot
  corrections discovered by host and live Rocky verification; `675653e`,
  `97d7975`, and `1ce5471` document rejected scanout/overlapping-session
  experiments; `b65efaa` restores the reliable PAM/logind order and coordinates
  the final fade-through-dark transition; `c5e1e53`, `33876f2`, and `b5dbcae`
  close normal-exit and crash-restart descendant leaks with deterministic and
  live Rocky evidence; `5cd54c7` implements the approved Horizon composition
  and wallpaper deployment; `0c97e25` removes the focus glow and smooths the
  coordinated handoff; `8376a88` makes the test-VM login reproducibly
  `outpost` / `outpost`

## Review policy and outcome
Human checkpoint. The project owner authorized creation and iterative execution
of this gate through technical passage and current-VM deployment on 2026-12-19,
with a stop for final live Rocky behavior, visual quality, transition quality,
and evidence acceptance. Direct interaction invalidated the initial
`52ffd62` transition claim; transition correction `b65efaa` and lifecycle
corrections through `b5dbcae` passed their final host and Rocky matrices. On
2026-12-20 the project owner rejected the retained greeter's visual fidelity:
the approved mockup is the exact target, not a loose direction. Visual
acceptance is reopened for implementation and pixel comparison. The gate
has now technically passed the complete post-visual audit and remains in
`gates-todo/` until project-owner acceptance. The owner's follow-up focus and
transition refinement is implemented in `0c97e25`, deployed, and verified in
the retained VM. The project owner explicitly accepted Gate 6.97 on 2026-12-20
and authorized Gate 6.5 as the next dedicated security checkpoint. Publication
and merge remain separate decisions.
