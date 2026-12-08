# Update and rollback

## Source
Decomposes update, interruption, rollback, and recovery from legacy Gates 19
and 20.

## Goal
Select and prove an update foundation that applies a real Rocky system update
in QEMU and recovers predictably from interruption, power loss, reboot failure,
and an unhealthy updated system.

## Approved scope
- Compare traditional mutable RPM, transactional/image-based, and hybrid models
  against reproducibility, customization, policy, interruption, boot, rollback,
  storage, and maintenance requirements.
- Implement the smallest end-to-end update and rollback path through the Gate
  7.1 broker pattern and accepted Gate 7 interface.
- Preserve provenance, personal/root/managed policy, progress, logs, and recovery
  evidence across restart and offline operation.
- Inject download, transaction, power-loss, reboot, health-check, and rollback
  failures in disposable Rocky ARM64 QEMU images.

## Non-goals
- General release publication or unattended fleet rollout.
- Silently selecting technology from preference rather than evidence.
- Weakening rollback or recovery criteria to match a chosen implementation.

## Completed work
- [ ] None.

## Remaining work
- [ ] Record alternatives, evidence, selected model, and rejected tradeoffs.
- [ ] Implement one real update, health decision, rollback, and recovery path.
- [ ] Execute the complete interruption and boot-failure matrix.

## Acceptance criteria
- A clean pre-update state, update payload, resulting state, and provenance are
  reproducible and attributable.
- Interrupted download or application never reports success or leaves an
  unaccounted mixed state.
- Failed reboot or failed post-update health returns the user to a known usable
  state through an understandable rollback or recovery path.
- Update, rollback, and recovery work with the AI agent disabled and after the
  network becomes unavailable once required inputs are present.
- Root and central-management restrictions remain visible and enforced.

## Verification plan
- Reproducible update fixture -> identical inputs produce the expected package
  or image state and provenance.
- Failure/power injection matrix -> every interruption reaches its recorded
  success, rollback, retry, or unrecoverable state.
- Boot-health tests -> failed updated boot selects or offers the accepted known
  good recovery path.
- Runnable Rocky ARM64 QEMU demonstration -> project owner applies a real
  update, observes failure, reboots, rolls back, and confirms recovered state.

## Evidence
- Not run.

## Decisions and limitations
- Gate 7.1 is required.
- The update foundation remains an open decision until this gate's comparison
  and failure evidence is accepted.

## Delivery strategy
- Working branch: must be confirmed before execution
- Intended base: must be confirmed before execution
- Pull request: not authorized
- Planned commits: comparison/decision, update path, rollback/health, failure evidence
- Actual commits: pending

## Review policy and outcome
Human QEMU architecture, failure, and recovery demonstration checkpoint. No
automatic closure.
