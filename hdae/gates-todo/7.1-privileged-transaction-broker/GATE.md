# Privileged transaction broker

## Source
Decomposes the privileged-operation foundation from legacy Gate 19.

## Goal
Prove one narrow policy-aware privileged operation end to end with explicit
authorization, progress, audit, interruption, denial, restart, and recovery.

## Approved scope
- Define the smallest broker protocol and one representative system-care
  transaction selected during gate alignment.
- Enforce caller identity, effective personal/root/managed policy, narrow
  arguments, SELinux boundaries, timeouts, cancellation, and idempotent restart.
- Persist an attributable audit record without exposing secrets.
- Connect the accepted Gate 7 interface to the real broker operation.

## Non-goals
- A general root service, shell, command runner, or arbitrary package-manager
  interface.
- Implementing every system-care operation.
- Choosing the complete update and rollback model.

## Completed work
- [ ] None.

## Remaining work
- [ ] Select the representative operation and threat model.
- [ ] Implement the narrow broker, policy checks, transaction state, and audit.
- [ ] Demonstrate success, denial, cancellation, crash, restart, and tamper paths.

## Acceptance criteria
- The broker can perform only its named operation with validated inputs.
- Missing, invalid, conflicting, revoked, or tampered authority fails closed.
- Cancellation, client failure, broker restart, and repeated requests leave one
  deterministic transaction state and no silent partial success.
- The interface shows progress, authority source, result, and recovery without
  exposing general root control.
- Audit records are attributable, bounded, and redact secrets.

## Verification plan
- Contract and negative tests -> only the named operation and valid inputs pass.
- Policy/SELinux tests -> allowed and denied callers receive exact outcomes.
- Failure injection -> cancellation, crash, restart, replay, and tamper cases
  converge to the expected transaction state.
- Runnable Rocky ARM64 QEMU demonstration -> project owner performs, denies,
  interrupts, restarts, and recovers the operation through the accepted GUI.

## Evidence
- Not run.

## Decisions and limitations
- Gate 7 experience acceptance is required.
- Additional brokers require separate bounded gates or explicit expansion after
  this pattern is accepted.

## Delivery strategy
- Working branch: must be confirmed before execution
- Intended base: must be confirmed before execution
- Pull request: not authorized
- Planned commits: contract/threat model, broker/policy, GUI integration, failure evidence
- Actual commits: pending

## Review policy and outcome
Human QEMU security and interaction demonstration checkpoint. No automatic
closure.
