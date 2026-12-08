# Integrated alpha and hardware qualification

## Source
Consolidates legacy Gates 9.5, 9.25, and 21.

## Goal
Produce a reproducible Rocky Linux 10 alpha and qualify the complete Outpost
session on representative hardware without weakening the accepted VM,
performance, security, accessibility, or recovery contracts.

## Approved scope
- Integrate accepted outputs of Gates 4 through 7.4 into reproducible packages
  and a Rocky Linux session/image.
- Run actual-hardware graphics, input, power, suspend/resume, and resource tests.
- Revisit multi-monitor design only when representative hardware and an
  accepted test environment exist; implement it only after its design checkpoint.
- Validate end-to-end personal, managed, agent-off, offline, failure, update,
  rollback, safe-mode, recovery, and accessibility journeys.
- Retain QEMU and hardware visual/performance/security evidence.

## Non-goals
- General availability, broad hardware certification, release publication, or
  unsupported toolkit claims.
- Bypassing a failed prerequisite to produce a demonstration.
- Silent performance-budget or security-criterion reductions.

## Completed work
- [ ] None.

## Remaining work
- [ ] Confirm target hardware and multi-monitor return condition.
- [ ] Build reproducible integrated alpha artifacts.
- [ ] Execute full VM and hardware qualification matrix.
- [ ] Present release-readiness evidence without publishing.

## Acceptance criteria
- Clean inputs reproducibly build and install the alpha with complete provenance.
- Pointer, keyboard, window, Workspace, Overview, workflow, policy, update, and
  recovery journeys pass end to end.
- Overview remains always live for every Workspace under representative terminal,
  browser, animation, and multi-Workspace load.
- Every application and descendant process remains inside its Workspace
  container, and undeclared cross-Workspace access fails closed.
- QEMU software rendering and actual hardware meet their accepted budgets.
- Idle, active, animated, multi-Workspace, and long-soak workloads do not show
  progressive latency, CPU, memory, wakeup, or damage growth.
- Security, agent off-state, offline, accessibility, personal/managed, rollback,
  safe-mode, and recovery criteria pass.
- Multi-monitor is either accepted and qualified or explicitly deferred with a
  recorded product limitation; it is never silently assumed.

## Verification plan
- Clean reproducible build/install -> recorded provenance and expected outputs.
- End-to-end Rocky QEMU suite -> all prerequisite regressions pass.
- Fixed hardware performance and soak suite -> all accepted budgets pass.
- Failure/power/recovery matrix -> state and work remain trustworthy.
- Human hands-on review -> visual quality, responsiveness, and recovery accepted.

## Evidence
- Not run.

## Decisions and limitations
- Representative hardware and multi-monitor environment remain to be selected.
- Gate passage does not authorize publication or release.

## Delivery strategy
- Working branch: must be confirmed before execution
- Intended base: must be confirmed before execution
- Pull request: not authorized
- Planned commits: integration, packaging/image, hardware/multi-monitor, evidence
- Actual commits: pending

## Review policy and outcome
Final human alpha checkpoint. No release, push, merge, or publication is authorized.
