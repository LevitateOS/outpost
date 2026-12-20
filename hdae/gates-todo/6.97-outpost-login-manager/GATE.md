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

## Remaining work
- [ ] Add OLM process, protocol, PAM, session-catalog, privilege-drop, and
  lifecycle contracts with deterministic tests.
- [ ] Add the unprivileged greeter account, PAM policy, native Horizon greeter,
  shared four-square identity asset, and accessibility behavior.
- [ ] Replace the two existing Outpost units with the sole hardened OLM unit
  and move the network broker under OLM supervision.
- [ ] Implement authenticated session startup, environment construction,
  logout, crash return, and the accepted transition/reduced-motion behavior.
- [ ] Add persistent guest and retained harness diagnostics.
- [ ] Run host checks, Rocky builds, PAM/security matrices, failure injection,
  regression suites, and full QEMU verification.
- [ ] Deploy the exact committed build to the current VM and complete the live
  keyboard, pointer, authentication, session override, logout, recovery, and
  visual review.
- [ ] Present the passed gate for project-owner acceptance.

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
- Remaining implementation and verification evidence: pending.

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

## Delivery strategy
- Working branch: `hdae/6.97-outpost-login-manager`
- Intended base: `main` at `9d4713e`
- Pull request: intended after the gate passes and the project owner separately
  authorizes publication
- Planned commits: gate and accepted design contract; OLM process and protocol;
  PAM/session lifecycle; native greeter and shared identity; sole-service and
  network-broker migration; persistent logging and QEMU diagnostics; Rocky
  verification and checkpoint evidence
- Actual commits: `35e0bf9` gate and accepted design contract; `1932961` OLM
  protocol and session contracts; PAM/session lifecycle pending

## Review policy and outcome
Human checkpoint. The project owner authorized creation and iterative execution
of this gate through technical passage and current-VM deployment on 2026-12-19,
with a stop for final live Rocky behavior, visual quality, transition quality,
and evidence acceptance. The gate remains in `gates-todo/` after technical
passage until that review. Publication and merge remain separate decisions.
