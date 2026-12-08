# Isolation, agents, and policy

## Source
Consolidates legacy Gates 9.44, policy portions of 9.46, and Gates 14 through 17.

## Goal
Implement one comprehensible authority model for Workspaces, applications,
agents, personal owners, and managed systems with explicit capabilities,
visible enforcement, auditing, revocation, and recovery.

## Approved scope
- Define and implement Workspace supervisors and inherited application policy.
- Create exactly one containerized isolation domain per Workspace; every
  application and descendant process launched there must remain attributable to
  and execute within that domain.
- Define process, filesystem, resource, network, clipboard, persistence, and
  IPC, device, and sharing boundaries with useful presets and advanced controls.
- Start with remote API-based AI providers and implement visible execution,
  interruption, audit, recovery, secret handling, data-egress controls, and a
  complete enforced off-state.
- Implement local user settings with visibly attributable root-level and
  central-management overrides. Define deterministic precedence, trust, offline
  behavior, enrollment, revocation, and owner recovery before implementation.
- Use narrow audited privileged brokers and Rocky Linux SELinux integration.

## Non-goals
- Ambient compositor, user, shell, or root authority.
- An agent required for ordinary work, administration, or recovery.
- Additional nested or per-application container layers that lack an accepted
  threat-model benefit.
- Broad system-care operations owned by Gate 7.

## Completed work
- [ ] None.

## Remaining work
- [ ] Approve threat model, authority UX, presets, and recovery semantics.
- [ ] Implement and verify isolation, policy, agents, brokers, and audit.
- [ ] Validate negative, hostile, restart, offline, and tamper paths.

## Acceptance criteria
- Every application and subprocess inherits one attributable effective policy.
- Every application and descendant process runs in exactly one Workspace
  container; undeclared cross-Workspace process, filesystem, network, IPC,
  device, clipboard, persistence, or capability access fails closed.
- Invalid, missing, conflicting, expired, revoked, or tampered authority fails safely.
- Agent actions are capability-bounded, visible, interruptible, auditable, and
  absent in the enforced off-state.
- Personal owners retain control unless they opt into restrictions; managed
  overrides are visibly attributable and cannot be misrepresented as local choice.
- No component receives ambient root, shell, compositor, or cross-Workspace authority.
- Restart, offline, revocation, and recovery preserve policy and audit integrity.

## Verification plan
- Threat-model and effective-policy matrices -> complete and deterministic.
- Process/filesystem/network/clipboard probes -> allowed and denied cases exact.
- Process-tree and container attribution -> every launched process belongs to
  its originating Workspace and no undeclared cross-Workspace access succeeds.
- Agent hostile/denied/offline/off-state suite -> no undeclared action executes.
- Policy tamper/restart/reconnect suite -> effective state and audit remain correct.
- Human review -> authority, consent, management, and recovery are understandable.
- Runnable QEMU demonstration -> project owner can launch terminal/browser
  processes in separate Workspaces, observe isolation and effective policy,
  exercise explicit sharing, deny cross-Workspace access, and turn agents fully
  off.

## Evidence
- Not run.

## Decisions and limitations
- Design and threat-model approval precede implementation within this gate.
- Security claims require fresh Rocky evidence, not inheritance from the legacy project.

## Delivery strategy
- Working branch: must be confirmed before execution
- Intended base: must be confirmed before execution
- Pull request: not authorized
- Planned commits: threat/design, Workspace policy, agent capabilities, managed policy, evidence
- Actual commits: pending

## Review policy and outcome
Human QEMU security and product demonstration checkpoint. No automatic closure.
