# Reproducible distribution

## Source
Decomposes packaging, image, installation, first-boot, provenance, and
customization boundaries from legacy Gate 20.

## Goal
Reproducibly build and install the accepted Outpost and system-care stack from
recorded inputs while preserving clear personal, root, and managed
customization and recovery boundaries.

## Approved scope
- Build reproducible Rocky packages and image inputs for the accepted outputs of
  prior gates.
- Define installation, first boot, provenance, local customization, root
  configuration, central-management enrollment, interruption, retry, and
  recovery behavior.
- Start from the documented Rocky Linux 10 AArch64 cloud QCOW base for QEMU
  qualification.
- Prove that installation and customization do not require patched or forked
  dependencies or hidden host state.

## Non-goals
- General-availability release, publication, signing-service deployment, or
  broad hardware certification.
- Treating the developer's Mac or caches as undeclared build inputs.
- Bypassing failed update, rollback, or safe-mode prerequisites.

## Completed work
- [ ] None.

## Remaining work
- [ ] Record the package, image, provenance, and customization contracts.
- [ ] Implement reproducible builds, install, first boot, and enrollment paths.
- [ ] Demonstrate clean rebuild, interrupted install, retry, and recovery.

## Acceptance criteria
- Recorded clean inputs reproduce the expected packages and image within
  explicitly documented reproducibility limits.
- Every dependency is pristine upstream and pinned through ordinary package or
  Cargo metadata; no product patch, fork, or modified vendored copy is present.
- A fresh Rocky ARM64 cloud image installs and enters the accepted first-boot
  flow without hidden host state.
- User settings, root configuration, and central management have deterministic,
  visible precedence and survive supported update and recovery operations.
- Interrupted installation or enrollment resumes, retries, rolls back, or
  reports an honest unrecoverable state without false success.

## Verification plan
- Clean package/image rebuild -> recorded inputs and expected provenance with no
  undeclared host dependency.
- Dependency audit -> no patch, fork, or modified vendored dependency.
- Fresh cloud-image install -> accepted first boot and local/managed setup.
- Failure injection -> interrupted install, enrollment, retry, and recovery
  reach exact expected states.
- Runnable Rocky ARM64 QEMU demonstration -> project owner observes clean
  install, first boot, configuration precedence, interruption, and recovery.

## Evidence
- Not run.

## Decisions and limitations
- Gates 7.2 and 7.3 are prerequisites.
- Gate 8 owns actual-hardware qualification and release-readiness evidence.

## Delivery strategy
- Working branch: must be confirmed before execution
- Intended base: must be confirmed before execution
- Pull request: not authorized
- Planned commits: package/image contract, build/install, first boot/policy, evidence
- Actual commits: pending

## Review policy and outcome
Human reproducibility, installation, and recovery demonstration checkpoint. No
release or publication is authorized.
