# Managed policy lifecycle

## Source
Deferred from Gate 6 when the project owner narrowed that checkpoint to the
high-impact Workspace isolation foundation.

## Goal
Add centrally managed restrictions with explicit enrollment, attribution,
offline behavior, revocation, and owner recovery.

## Approved scope
- Define deterministic default, user, root, and central-policy precedence.
- Define enrollment, trust, update, offline, revocation, attribution, recovery,
  and tamper behavior.
- Preserve restrict-only semantics across every policy source.

## Non-goals
- Allowing central policy to grant authority prohibited by lower platform
  boundaries.
- Replacing the current root-owned local restrict-only machine policy.
- Blocking the current Gate 6 checkpoint.

## Completed work
- [x] Preserve this work as a separate deferred gate.

## Remaining work
- [ ] Align ownership, trust anchors, enrollment UX, transport, recovery, and
  administrator evidence requirements.
- [ ] Implement and verify the approved lifecycle.

## Acceptance criteria
- Managed restrictions are visibly attributable and cannot be misrepresented
  as user choice.
- Invalid, expired, revoked, unavailable, or tampered policy fails according to
  an approved deterministic offline contract.
- A user cannot weaken enforced restrictions.

## Verification plan
- Precedence and lifecycle tests -> exact effective policy and attribution.
- Offline, revocation, tamper, and recovery suite -> approved fail-closed state.
- Human QEMU review -> management and owner recovery are understandable.

## Evidence
- Not run; the gate is deferred.

## Decisions and limitations
- Gate 6 includes only defaults, user preference, and optional trusted
  root-owned restrict-only local machine policy.
- Return condition: direct project-owner reactivation with a selected central
  authority and offline/recovery contract.

## Delivery strategy
- Working branch: to be selected on reactivation
- Intended base: to be selected on reactivation
- Pull request: not intended while deferred
- Planned commits: policy lifecycle; trust and transport; UX; hostile evidence
- Actual commits: none

## Review policy and outcome
Deferred by the project owner. A future implementation remains a human policy
and recovery checkpoint.
