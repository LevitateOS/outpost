# Administrator policy enforcement

## Source
Product-team administrator-lockdown requirements supplied by the project owner
on 2026-12-20 after Gate 6.5 publication. The project owner approved the
layered system-ceiling and per-Workspace restriction architecture on
2026-12-20.

## Goal
Let a root administrator impose an unavoidable machine-wide authority ceiling
while users may further restrict each Workspace at creation time. Enforce the
intersection on the complete Workspace environment, including third-party
processes, rather than merely hiding Outpost controls.

## Approved scope
- Extend the strict root-owned, restrict-only machine policy with versioned
  controls for privilege escalation, camera, microphone, USB classes, file
  persistence, account management, run dialogs, shell extensions, software
  installation and updates, Wi-Fi/VPN editing, RDP/screen sharing, service and
  system configuration, power actions, theming, and keybindings.
- Add matching user-selectable per-Workspace restrictions where a Workspace
  may remove authority allowed by root but can never restore authority denied
  by root.
- Seal the effective Workspace policy at Workspace start. User changes require
  restarting that Workspace and cannot mutate a running boundary.
- Apply a newly tightened machine policy immediately where safe revocation is
  supported; otherwise terminate affected Workspaces safely. A relaxed machine
  policy grants no new authority until Workspace restart.
- Enforce privilege, device, media, filesystem, service, system, network,
  package, remote-access, and shell restrictions at their trusted namespace,
  capability, PipeWire, device, polkit, broker, compositor-protocol, or process
  boundary. UI state alone is never enforcement.
- Apply machine restrictions to every process in the graphical session where
  the operating-system boundary is machine-wide. Apply Workspace restrictions
  to every process inside that Workspace, including Host Access applications.
- Add OLM/PAM controls for an administrator banner, smart-card-only
  authentication, failed-attempt limits, and required screen-lock behavior.
- Show the effective state and its root or Workspace source in Workspace
  creation, summary, and Settings without exposing sensitive policy data.
- Retain deterministic audit evidence for effective policy, denial source,
  revocation, Workspace termination, restart, and recovery.

## Non-goals
- Central enrollment, transport, trust anchors, remote distribution, offline
  managed-policy expiry, or revocation; those remain Gate 6.3.
- A general root command runner, arbitrary service controller, or unrestricted
  package-manager interface.
- Per-application grants that bypass the sealed Workspace boundary.
- Claiming restrictions that only hide first-party UI while third-party
  processes retain the prohibited authority.
- Replacing PAM, polkit, NetworkManager, PipeWire, udev/logind, SELinux, or
  operating-system policy with an Outpost-only simulation.
- Multi-seat or multi-display qualification, release packaging, or publication.

## Completed work
- [x] Align the layered machine-ceiling and Workspace-restriction model.
- [x] Confirm policy applies to the complete Workspace environment.
- [x] Select sealed-at-start Workspace policy and tightened-policy revocation.
- [x] Create the dedicated branch and durable gate record.
- [x] Define strict versioned machine, requested Workspace, sealed effective,
  and runtime-state policy contracts with canonical encoding and attribution.
- [x] Add Workspace creation and summary controls that distinguish
  administrator restriction, Workspace restriction, and unavailable backend.
- [x] Enforce root, device, media, persistence, system/service, software,
  network, remote-access, portal, D-Bus, and compositor authority boundaries.
- [x] Add atomic machine-policy reload with restrictive Workspace restart and
  deferred relaxation.
- [x] Add OLM banner, smart-card-only, failed-attempt, and required-lock policy
  controls through PAM and the authenticated compositor session.
- [x] Pass component, hostile-process, targeted, full-MLS, `stig`, `stig_gui`,
  architecture, QEMU-harness, formatting, and strict-Clippy verification.

## Remaining work
- [ ] Project-owner policy, security, interaction, and recovery review in the
  retained Rocky VM.

## Acceptance criteria
- Effective authority is exactly the intersection of operating-system limits,
  root machine policy, and the sealed requested Workspace policy.
- A Workspace cannot enable any capability denied by root, and user preferences
  cannot weaken, mask, or misattribute administrator restrictions.
- Every prohibited capability is denied to arbitrary third-party processes in
  the affected environment, not only to Outpost applications or controls.
- Root-disabled Workspaces cannot gain privilege through setuid, file
  capabilities, ambient capabilities, user namespaces, polkit, service calls,
  or a broker path.
- Camera, microphone, USB, system/service configuration, software changes,
  Wi-Fi/VPN editing, RDP, screen sharing, and persistent file access each have
  deterministic allowed and denied evidence at the real enforcement boundary.
- Login banner, smart-card-only, failed-attempt, and screen-lock policy use the
  operating system's PAM/session mechanisms and fail closed without leaking
  account or credential information.
- A tightened machine policy revokes authority or safely terminates affected
  Workspaces; a relaxed policy grants nothing until restart.
- Invalid, ambiguous, unknown-version, duplicate, symlinked, non-root-owned,
  writable, replaced, or tampered policy is rejected without silently falling
  back to a less restrictive state.
- UI surfaces truthfully distinguish administrator restriction, Workspace
  restriction, unavailable backend, and user choice.
- Existing OLM, SELinux/MLS/STIG, compositor, Shell, Workspace, applications,
  architecture, and QEMU contracts remain green.

## Verification plan
- Policy parser/model tests -> canonical round trips, exact intersections,
  restrict-only precedence, source attribution, and every invalid/tamper case.
- Workspace launcher hostile-process suite -> setuid, capabilities, namespace,
  direct device, D-Bus, PipeWire, filesystem, network, package, and service
  bypass attempts receive the exact denied result.
- Machine-policy reload suite -> tightening revokes or terminates, relaxation
  waits for restart, stale processes retain no prohibited authority, and audit
  state names the enforcing source.
- OLM/PAM integration suite -> banner, smart-card-only, lockout, screen lock,
  cancellation, restart, recovery, and secret-free logs.
- SELinux targeted and full-MLS plus `stig` and `stig_gui` disposable matrices
  -> no unexpected AVCs, no policy weakening, and complete login/Workspace/
  logout/reboot recovery.
- Clean Rocky Linux 10 AArch64 QEMU demonstration -> project owner creates
  differently restricted Workspaces, observes locked attribution, attempts
  third-party bypasses, tightens root policy, and verifies safe recovery.
- Existing component and application suites, formatting, strict Clippy,
  architecture, and QEMU harness contracts -> no regression.

## Evidence
- Commits `b73fe40` through `f0c877d` implement the versioned policy model,
  Workspace controls, namespace/device/media/persistence boundaries, filtered
  system D-Bus, system mutation restrictions, atomic reload, OLM/PAM controls,
  authenticated locking, preserved filtered-bus upstream access, and
  compositor process-ancestry authorization.
- Policy/model tests cover canonical round trips, exact restrict-only
  intersection, denial-source attribution, compatibility, malformed/duplicate
  data, symlinks, ownership/mode checks, tamper, and fail-closed behavior.
- Rocky Workspace verification passed library 33/33, supervisor 17/17,
  Ptyxis compatibility 1/1, and strict Clippy. Rocky compositor verification
  passed 103/103 and strict Clippy. Architecture passed 6/6; the QEMU harness
  contract and `make architecture-check qemu-check` passed.
- Live Rocky hostile-process evidence denied setuid/capability/user-namespace,
  device, portal, persistence, package, service, system-configuration, and
  filtered-D-Bus bypasses at their enforcement boundary. NetworkManager reads
  continued through the filtered proxy while systemd and Accounts calls were
  denied. An SSH process outside all Workspaces was reset when it attempted the
  compositor control socket, with an attributable compositor warning and no
  state change.
- Live reload evidence restarted running Workspaces after a tighter machine
  policy, deferred relaxed authority until restart, and retained the previous
  boundary after malformed replacement. OLM evidence covered banner,
  smart-card-only selection, failed-attempt parsing/fail-closed behavior,
  required lock, wrong/correct unlock, lock-process recovery, and same-session
  compositor continuity.
- Exact-head disposable security matrices passed and retained evidence at:
  `.cache/outpost-qemu/security-evidence/20261221T143102Z-targeted`,
  `20261221T143404Z-mls`, `20261221T143949Z-stig`, and
  `20261221T144708Z-stig_gui`. They cover login, Workspace, logout, greeter
  recovery, MLS unavailable-level failure, STIG password/PAM/audit/filesystem/
  service controls, forced-child recovery, and reboot.
- The first refreshed targeted run correctly exposed that the legacy QEMU
  harness bypassed Workspace ancestry by writing the compositor control socket
  from SSH. Commit `5635dab` moved verification to trusted compositor input and
  added a harness contract rejecting that bypass; the complete matrix then
  passed.

## Decisions and limitations
- Root policy is machine-wide and restrict-only. Per-user/group policy and
  centrally distributed policy are deferred to Gate 6.3.
- Workspace policy is sealed at start. Changing user selections requires a
  Workspace restart.
- Tightening root policy must not wait for user cooperation. Relaxing it never
  expands a running Workspace.
- Host Access retains normal host files and environment only within the
  effective machine and Workspace capability boundary; it is not exempt from
  device, privilege, media, service, or system restrictions.
- Microphone and screen capture normally traverse PipeWire rather than a simple
  `/dev` node, so direct device filtering alone cannot satisfy those criteria.
- System configuration and service controls require bounded named operations;
  this gate does not authorize a general privileged broker.
- Keybindings, run-dialog, and shell-extension policy backends are unavailable
  in this build. The UI truthfully marks them unavailable and cannot toggle
  them; no unimplemented restriction is presented as enforced.
- macOS cannot build the Linux-only compositor and supervisor all-targets
  because `libudev`, `libseat`, signalfd, and prctl are unavailable. Rocky Linux
  component tests and strict Clippy are authoritative for those targets.
- This is a human security and interaction checkpoint. Passing tests do not
  close the gate without project-owner review.

## Delivery strategy
- Working branch: `hdae/6.55-administrator-policy`
- Intended base: merged `main` at `98a2725`
- Pull request: [#19](https://github.com/gmkurtzer/outpost/pull/19), opened
  after technical passage and explicit project-owner publication authorization
- Planned commits: gate and policy contract; Workspace policy and UX; privilege
  and device enforcement; system/media/network enforcement; OLM/PAM controls;
  revocation/audit lifecycle; Rocky/STIG evidence and final documentation
- Actual commits: `8c503e9`, `b73fe40`, `8d7aa1d`, `7a1016a`, `459ee65`,
  `7052a14`, `b071126`, `fe7dc9a`, `9cd583b`, `28841ad`, `ab3d8b9`,
  `f0c877d`, `5635dab`, and `f11144a`

## Review policy and outcome
Human checkpoint. The project owner approved the complete layered architecture
and authorized implementation on 2026-12-20. Deterministic hostile-process,
Rocky, targeted, full-MLS, `stig`, and `stig_gui` evidence is complete. Stop for
policy, security, interaction, and recovery review. Publication remains a
separate decision.
