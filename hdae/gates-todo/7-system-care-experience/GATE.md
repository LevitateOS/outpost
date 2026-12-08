# System-care experience

## Source
Consolidates the experience and product decisions from legacy Gates 18 through
20 before privileged implementation begins.

## Goal
Approve an understandable system-care model for health, updates, rollback,
diagnostics, safe mode, installation, and recovery that works without an agent,
network, or terminal.

## Approved scope
- Design health, account, storage, network, hardware, update, provenance,
  progress, interruption, failure, rollback, safe-mode, diagnostic, backup,
  support, and recovery journeys.
- Cover personal systems and visibly attributable root and central-management
  constraints.
- Compare traditional mutable RPM, transactional/image-based, and hybrid update
  models in user-visible terms without selecting one silently.
- Build an interactive native prototype for normal, degraded, failed, offline,
  rollback, recovery, and unrecoverable states.

## Non-goals
- Performing real privileged operations.
- Selecting an update model without Gate 7.2 failure and rollback evidence.
- A root shell or package-manager GUI as the user model.
- Agent-only, network-only, terminal-only, or paid-service-only recovery.

## Completed work
- [ ] None.

## Remaining work
- [ ] Approve terminology, state model, authority presentation, and journeys.
- [ ] Demonstrate the interactive system-care and recovery prototype.
- [ ] Record the questions that Gate 7.1 through Gate 7.4 must prove.

## Acceptance criteria
- Nontechnical users understand state, provenance, consequence, progress,
  failure, rollback, and recovery without Linux jargon.
- Personal, root, and centrally managed authority is always visible and cannot
  be misrepresented as a local user choice.
- Essential diagnosis and recovery have complete agent-off, offline, and
  terminal-unavailable paths.
- Every consequential operation previews its effect, interruption behavior,
  success evidence, failure state, and recovery path.
- The prototype exposes no general root shell or ambient privileged control.

## Verification plan
- Journey/state matrix audit -> every normal, degraded, failed, offline,
  rollback, recovery, and unrecoverable state has an accepted path.
- Authority audit -> every restricted or managed choice identifies its source.
- Interactive native prototype -> project owner exercises update, failure,
  rollback, safe-mode, diagnostic, and recovery journeys and approves or rejects
  the behavior.

## Evidence
- Not run.

## Decisions and limitations
- This gate accepts the user model, not the underlying update technology.
- Gate 7.2 selects the update/rollback foundation from reproducible QEMU
  evidence.

## Delivery strategy
- Working branch: must be confirmed before execution
- Intended base: must be confirmed before execution
- Pull request: not authorized
- Planned commits: state model, native prototype, accepted journeys and evidence
- Actual commits: pending

## Review policy and outcome
Human interactive demonstration checkpoint. Gate 7.1 may not begin until the
project owner explicitly accepts the system-care experience.
