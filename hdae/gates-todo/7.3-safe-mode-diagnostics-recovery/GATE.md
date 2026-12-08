# Safe mode, diagnostics, and recovery

## Source
Decomposes health, diagnostics, safe mode, support evidence, and recovery from
legacy Gates 18 through 20.

## Goal
Provide a bounded recovery environment that can diagnose and repair supported
failures without an AI agent, network connection, terminal, or normally working
Outpost session.

## Approved scope
- Define safe-mode entry, minimal trusted components, health checks, supported
  repairs, backup/restore boundaries, and unrecoverable-state behavior.
- Produce a privacy-reviewed support bundle with provenance, redaction, and
  explicit user control.
- Connect accepted Gate 7 journeys to real diagnostic and recovery operations
  through narrow Gate 7.1 broker patterns.
- Inject service, configuration, storage-pressure, graphics/session, policy,
  update-state, and diagnostic failures in Rocky ARM64 QEMU.

## Non-goals
- A general rescue shell as the user experience.
- Pretending every hardware or filesystem failure is automatically repairable.
- Network-, agent-, or paid-service-only diagnosis and recovery.

## Completed work
- [ ] None.

## Remaining work
- [ ] Approve the supported failure and repair matrix.
- [ ] Implement safe mode, diagnostics, support evidence, and bounded repairs.
- [ ] Demonstrate offline and agent-off degraded boot and recovery.

## Acceptance criteria
- Safe mode starts when the ordinary session cannot and clearly states its
  reduced capabilities.
- Supported failures are identified with attributable evidence and bounded
  repair actions; unsupported failures are reported honestly.
- Essential diagnosis, backup access, rollback, and supported repair work with
  agent, network, and terminal unavailable.
- Support evidence is previewable, redacted, provenance-bearing, and exported
  only through explicit user action.
- Failed or interrupted repair retains a deterministic recoverable state.

## Verification plan
- Degraded-boot fixtures -> each supported failure enters the expected safe-mode
  state and exposes only accepted operations.
- Offline/agent-off matrix -> essential diagnosis and recovery complete.
- Privacy/redaction tests -> secrets and excluded user content do not enter the
  support bundle.
- Runnable Rocky ARM64 QEMU demonstration -> project owner boots degraded,
  diagnoses, exports evidence, repairs or rolls back, and returns to normal use.

## Evidence
- Not run.

## Decisions and limitations
- Gate 7.1 is required; Gate 7.2 update-state recovery is reused where relevant.
- Human review is required for the boundary between supported and unrecoverable
  failures.

## Delivery strategy
- Working branch: must be confirmed before execution
- Intended base: must be confirmed before execution
- Pull request: not authorized
- Planned commits: failure model, safe mode, diagnostics/privacy, recovery evidence
- Actual commits: pending

## Review policy and outcome
Human offline recovery and privacy demonstration checkpoint. No automatic
closure.
