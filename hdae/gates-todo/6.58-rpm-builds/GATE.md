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
Implementation in progress. No project-wide license grant exists; spec records
LicenseRef-Unspecified. Current /usr/local runtime paths are preserved rather
than broadening this task to executable relocation. Active skill:
.agents/skills/hdae-development/SKILL.md; reload after context shifts.
