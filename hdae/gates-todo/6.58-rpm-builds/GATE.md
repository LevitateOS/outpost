# RPM build targets

## Approved scope
Owner approved one complete outpost package on build/rpms after PR #22 merged.
`make rpm` builds natively on Rocky; `make qemu-rpm` builds in an isolated Rocky
QEMU guest. Both produce source and binary RPMs in the project root, ignored
along with staging/build directories. No installation, service selection,
release publishing, push or PR submission is authorized by this task.

## Plan and verification
- Spec and shared build/staging scripts, vendored locked dependency sources,
  existing runtime paths and config preservation; signed implementation commit.
- QEMU orchestration reuses pinned image, firmware and disposable overlay code.
- Deterministic staging tests cover executable modes, installed inventory,
  live-root rejection, ignored outputs and Make target routing.
- Run real QEMU build (calling native make rpm), query both artifact types,
  inspect payload and source contents, confirm no tracked/generated contamination.
- Document prerequisites, build/rebuild workflow, limitations and actual evidence.
- Return to owner with artifacts for review; no automatic closure.

## Checkpoint
Implementation and build verification passed; awaiting owner review. A later
project-wide licensing update applies Apache-2.0 to Outpost's original work,
preserves third-party terms, and records the complete binary license expression
in the spec.
Current /usr/local runtime paths are preserved rather than broadening this task
to executable relocation. Active skill:
.agents/skills/hdae-development/SKILL.md; reload after context shifts.

## Implementation and verification evidence
- Signed commits: `20108ae` adds packaging and QEMU orchestration; `c24f575`
  adds artifact verification and the Rust minimum; `41a1e04` selects the
  distribution compiler; `3bde7fb` corrects a source-inspection false positive.
- `make rpm-check`, `tests/check-qemu-harness.sh` and `git diff --check` pass.
- Initial QEMU build produced both RPM types from `20108ae89667` successfully.
- Full build from `41a1e047707c` with Rocky Rust/Cargo 1.97.1 passed frozen Cargo
  compilation and RPM staging checks. Post-build source inspection rejected
  the legitimate vendored `cc/src/target` module directory. The corrected check
  excludes vendored sources from the project build-directory rule, while still
  rejecting Git metadata and RPM files anywhere in the source archive.
- Final corrected `make qemu-rpm` from `3bde7fbb4ed5` exited 0 on Rocky 10
  AArch64 with packaged Rust/Cargo 1.97.1. It invokes native `make rpm`, builds
  all ten manifests with frozen dependencies, passes staging tests, and verifies
  source contents, binary inventory, architecture and setuid helper permissions.
- Outputs: `outpost-0.1.0-0.1.git3bde7fbb4ed5.el10.src.rpm` and
  `outpost-0.1.0-0.1.git3bde7fbb4ed5.el10.aarch64.rpm` in the project root.
  Both are ignored; no RPMs or generated build trees are tracked. Older test
  packages were removed. Logs remain under ignored `.cache/outpost-rpm/`.
- Next action: owner reviews build targets and artifacts. Gate remains open;
  no push, PR, publication or installation performed.
- Runtime installation and service behavior have not been exercised; this gate
  validates package construction and contents only.


## Approved follow-up: RPM-installed test VMs
Owner requested switching the VM tests to RPM installation on this branch.
Replace direct runtime file copying with DNF transactions for review, verification,
security-test setup and redeploy. Select the RPM for committed HEAD or build it
through the shared native target; reject mismatched packages. Keep service
selection and test-only journald configuration in the disposable VM harness.
Verify payload integrity/ownership and fresh greeter/authenticated desktop startup.
No changes to security probe behavior; no publication or push. Add a bounded
`make qemu-rpm-verify` startup test, document the workflow, and commit with sign-off.
Implemented in signed commit `bd27fca302a8`. `make rpm-check`,
`tests/check-qemu-harness.sh` and `git diff --check` pass. Fresh
`make qemu-rpm-verify` exited 0: built source/binary RPMs with frozen dependencies,
installed `outpost-0.1.0-0.1.gitbd27fca302a8.el10.aarch64` through DNF, verified
RPM identity, non-config payload integrity, runtime file ownership and helper
mode, started the packaged systemd unit, reached the greeter, authenticated the
disposable user and confirmed the live desktop and audio device. Guest shut down
cleanly. Log: ignored `.cache/outpost-rpm/qemu-install-test.log`.
The full historical performance/security matrix was not rerun; this verification
covers the changed package installation and startup path. Next: owner review.
Gate stays open; no push or PR.


## Approved follow-up: package-owned login manager selection
Owner requests RPM scriptlets that enable OLM, disable GDM and require the full
runtime dependencies. Implement selection at graphical boot without stopping an
active graphical session during installation/upgrade. Add the standard
`display-manager.service` alias, explicit external-command/service dependencies,
and desktop-cache maintenance. Harness must assert package-owned selection,
not perform it. Verify mock scriptlet install/upgrade/absent-GDM/failure behavior,
then real DNF install over enabled GDM, repeat install, reboot, greeter and desktop.
Same branch and review boundary; no push or publication. Next: run checks and
fresh `make qemu-rpm-verify` with signed implementation snapshot.


Scriptlet evidence: signed implementation `aabbf348a750`; `make rpm-check` and
harness checks pass. Fresh `make qemu-rpm-verify` exited 0 with actual GDM
installed/enabled first. DNF resolved runtime requirements, `%post` disabled GDM,
selected the OLM display-manager alias and graphical boot, and repeated DNF
installation preserved that state. After reboot OLM reached the greeter without
manual enable/start, then authentication and live desktop/audio readiness passed.
Log: `.cache/outpost-rpm/qemu-scriptlets-test.log`. No active GDM session was
terminated during installation. Final root RPM regeneration follows this evidence.

Final `make qemu-rpm` from `86df321cc877` exited 0, including artifact inspection.
Root outputs are `outpost-0.1.0-0.1.git86df321cc877.el10.src.rpm` and
`outpost-0.1.0-0.1.git86df321cc877.el10.aarch64.rpm`; both are ignored.
Older generated packages and the interrupted test-VM transfer were removed.
Logs: `.cache/outpost-rpm/qemu-scriptlets-build.log` and `qemu-build.log`.
Implementation and verification complete; awaiting owner review, no push or PR.


## Working-tree test regression
Owner reported `make qemu-test` rejecting tracked edits. Remove the committed-only
restriction from test/redeploy inputs, retaining it for release RPM targets.
A temporary Git index captures current tracked and non-ignored new files without
altering the user's staging area. Deleted files and ignored build artifacts are
excluded; modified content receives `.worktree.<tree-hash>` to prevent stale RPM
reuse. Regression fixtures cover clean/modified/staged/deleted/new sources,
ignored artifacts, stable identity, changed identity and index preservation.
`make rpm-check`, harness checks and `git diff --check` pass. The RPM installation
path is unchanged; no full VM rebuild was needed for this source-selection fix.
Same branch and open review boundary; no push or PR.


## Approved follow-up: always-clean RPM test target
Owner requests `make qemu-rpm-test`: always build both RPMs, then install into a
clean OS. Build the working-tree snapshot in a disposable builder, discard it,
and boot a separate overlay directly on the verified original Rocky cloud image.
Configure repositories and QEMU drivers only; let the RPM resolve all desktop
runtime dependencies. Reuse one shared guest RPM installer, assert no developer
base/source/compiler, reboot to the packaged greeter, and leave the GUI for review.
A headless override authenticates/checks desktop readiness and shuts down.
Contract/source/package checks pass; next: fresh end-to-end clean install run.
Same branch and owner review boundary; no push or PR authorized.


Clean-install evidence: signed implementation `42ed314e9b81`.
`OUTPOST_QEMU_SSH_PORT=2224 OUTPOST_QEMU_RPM_TEST_HEADLESS=1 make qemu-rpm-test`
exited 0. Default port 2222 was already in use; the existing VM was untouched.
Both source/binary RPMs were rebuilt and retrieved to the ignored project root.
Builder was discarded; install overlay used the original cloud image, asserted
no prepared-base marker, source checkout, Outpost or compilers, and let DNF
resolve the runtime dependencies. RPM ownership/integrity/mode and boot-selection
checks passed. OLM started automatically after reboot, authentication reached a
live desktop, and the headless VM powered off. Log:
`.cache/outpost-rpm/qemu-clean-test.log`; build log: `qemu-build.log`.
GUI mode uses the same build/install/boot path and retains the VM for owner review.
Host package/snapshot/harness checks pass. Next: owner review; no push or PR.


## PR delivery
Owner authorized submission of `build/rpms` to `main`. Submitted PR #23:
https://github.com/gmkurtzer/outpost/pull/23
RPM staging/snapshot/scriptlet/dependency and QEMU harness checks passed again
before submission. Gate remains open for owner review and merge. Solar flight-path
work is deferred until after that merge; no flight-path implementation included.
