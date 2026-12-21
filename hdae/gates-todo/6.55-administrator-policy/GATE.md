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

## Remaining work
- [ ] Define the versioned machine, requested Workspace, and effective policy
  schemas with strict parsing, canonical encoding, precedence, attribution,
  compatibility, tamper, and fail-closed tests.
- [ ] Extend Workspace creation and summary flows with the approved restriction
  controls, locked-state explanations, and restart requirements.
- [ ] Enforce privilege, camera, microphone, USB, persistence, system/service,
  package/update, network/VPN, remote-access, extension, theme, and keybinding
  restrictions on complete Workspace process trees.
- [ ] Enforce OLM banner, smart-card-only, failed-attempt, and screen-lock
  policies through PAM and trusted session boundaries.
- [ ] Add atomic machine-policy reload, restrictive-change revocation or safe
  Workspace termination, relaxed-change restart behavior, and attributable
  audit state.
- [ ] Pass unit, contract, hostile-process, tamper, restart, SELinux, STIG,
  Rocky QEMU, regression, and human interaction matrices.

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
- Existing Gate 6 machine policy already restricts Workspace profile, root,
  network, read/write shares, and required SELinux state through a strict
  root-owned file, but does not cover the new administrator surfaces.
- Existing Workspace isolation already applies `NO_NEW_PRIVS`, capability
  removal, namespaces, device views, and sealed policy to the Workspace process
  tree; this gate expands that same trusted boundary.
- Existing Gate 6.5 and OLM provide PAM, logind, SELinux targeted/full-MLS, and
  STIG/STIG-with-GUI evidence required by the login-policy work.
- Implementation evidence pending.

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
- This is a human security and interaction checkpoint. Passing tests do not
  close the gate without project-owner review.

## Delivery strategy
- Working branch: `hdae/6.55-administrator-policy`
- Intended base: merged `main` at `98a2725`
- Pull request: intended only after technical passage and explicit project-owner
  publication authorization
- Planned commits: gate and policy contract; Workspace policy and UX; privilege
  and device enforcement; system/media/network enforcement; OLM/PAM controls;
  revocation/audit lifecycle; Rocky/STIG evidence and final documentation
- Actual commits: pending

## Review policy and outcome
Human checkpoint. The project owner approved the complete layered architecture
and authorized implementation on 2026-12-20. Execute through deterministic
hostile-process and Rocky QEMU evidence, then stop for policy, security,
interaction, and recovery review. Publication remains a separate decision.
