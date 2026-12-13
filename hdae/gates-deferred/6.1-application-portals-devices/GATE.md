# Application portals and devices

## Source
Deferred from Gate 6 when the project owner narrowed that checkpoint to the
high-impact Workspace isolation foundation.

## Goal
Broker narrowly scoped application access to files, media, capture devices,
remote desktop, and other host resources across Workspace isolation boundaries.

## Approved scope
- Define authenticated application identity and one-time or persistent grants.
- Mediate file open/save, camera, microphone, screencast, remote desktop,
  removable devices, and related host services without ambient access.
- Record authority metadata without recording user content.

## Non-goals
- Weakening Host Access, Ephemeral, or Sandboxed isolation.
- Treating the existing Gate 5 permission demonstration as enforcement.
- Blocking the current Gate 6 checkpoint.

## Completed work
- [x] Preserve this work as a separate deferred gate.

## Remaining work
- [ ] Align the capability model, UX, brokers, and exact device scope.
- [ ] Implement deterministic positive, negative, stale, duplicate, tamper,
  revocation, and restart tests.

## Acceptance criteria
- Only an authenticated live grant can authorize its exact operation.
- Denied, unavailable, stale, duplicate, tampered, revoked, and cross-Workspace
  use fails closed.
- Applications cannot bypass mediation through an exposed host service.

## Verification plan
- Capability and broker contract tests -> exact allow and deny outcomes.
- Rocky hostile application matrix -> no undeclared host-resource access.
- Human QEMU review -> grant, denial, revocation, and attribution are clear.

## Evidence
- Not run; the gate is deferred.

## Decisions and limitations
- Gate 6 exposes only sealed folder shares and does not claim dynamic portals.
- Return condition: direct project-owner reactivation after Gate 6, with the
  exact device set and review boundary approved first.

## Delivery strategy
- Working branch: to be selected on reactivation
- Intended base: to be selected on reactivation
- Pull request: not intended while deferred
- Planned commits: capability contract; brokers; UX; hostile evidence
- Actual commits: none

## Review policy and outcome
Deferred by the project owner. A future implementation remains a human security
and Rocky QEMU checkpoint.
