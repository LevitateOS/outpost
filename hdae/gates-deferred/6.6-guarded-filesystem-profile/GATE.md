# Guarded filesystem profile

## Source
Deferred from Gate 6 after the project owner proposed, then intentionally
descoped, a fourth paranoid file-access-prompting option.

## Goal
Evaluate an optional Workspace profile that mediates filesystem access with
interactive decisions while preserving usable application behavior.

## Approved scope
- Define what accesses can be intercepted safely and truthfully.
- Design prompt, persistence, denial, audit-metadata, race, and noninteractive
  behavior.
- Compare kernel mediation and brokered-access approaches.

## Non-goals
- Claiming complete mediation from application toolkit hooks alone.
- Weakening the three existing Workspace profiles.
- Blocking the current Gate 6 checkpoint.

## Completed work
- [x] Preserve the concept as a separate deferred gate rather than expanding
  Gate 6.

## Remaining work
- [ ] Establish feasibility, threat model, user model, performance budget, and
  exact relationship to application portals.
- [ ] Implement only after the architecture and acceptance matrix are approved.

## Acceptance criteria
- The profile cannot be bypassed by using a different toolkit or direct syscall.
- Prompt races, daemonized access, denial, restart, and noninteractive behavior
  are deterministic and fail safely.
- The user can understand what is authorized without prompt fatigue obscuring
  the security boundary.

## Verification plan
- Cross-toolkit hostile filesystem suite -> every in-scope access is mediated.
- Race, daemon, restart, denial, and performance probes -> approved behavior.
- Human QEMU review -> prompting is understandable and usable.

## Evidence
- Not run; the gate is deferred.

## Decisions and limitations
- Return condition: direct project-owner reactivation after Gates 6 and 6.1,
  with feasibility and overlap resolved first.

## Delivery strategy
- Working branch: to be selected on reactivation
- Intended base: to be selected on reactivation
- Pull request: not intended while deferred
- Planned commits: feasibility; threat model; enforcement; UX; hostile evidence
- Actual commits: none

## Review policy and outcome
Deferred by the project owner. A future implementation remains a human security
and usability checkpoint.
