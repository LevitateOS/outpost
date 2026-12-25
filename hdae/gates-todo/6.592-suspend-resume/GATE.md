# Compositor suspend and resume recovery

## Approved scope and delivery
Owner approved diagnosis, seat resume handling, bounded frame recovery,
regression tests and laptop validation. Branch fix/suspend-resume starts from
fix/login-settings-polish f2e7018 and retains all existing fixes for the final PR.
Base for final PR: main. Stop for hardware review before push/merge.
No kernel changes, upstream dependency patches or desktop-policy changes.

## Evidence and hypothesis
Spark10 resumed the kernel on the same boot after 32m43s, but Outpost greeter
became unresponsive. PID1914 accumulated 22 minutes CPU; five-second strace
counted 54,520 epoll_pwait calls, zero timeouts in sampled trace. GDB showed
polling::Poller::wait_impl through calloop. Restarting OLM restored the UI.
Installed RPM e0198f6ae6f7. Code ignores seat notifications and has no recovery
for a missing page-flip completion; expired animation deadlines can spin while
flip_pending prevents rendering. Exact hardware trigger remains to validate.

## Acceptance and verification plan
- Deterministic tests: paused/pending outputs ignore expired render deadlines;
  missing flip reaches bounded recovery; normal completion cancels recovery.
- Seat pause stops input/DRM work; activation restores input and scanout using
  existing native paths. Recover failures remain bounded and logged.
- Format, full compositor tests and strict Clippy on Rocky, packaging checks.
- Install combined RPM preserving prior RPM fallback. Verify installed binary.
- Short and longer sleep tests on AC: same boot and compositor process, visible
  display and working onboard input, no busy loop or stalled frame state.
- User hardware confirmation is required; overnight reliability is not inferred
  from shorter tests. Failures stay open rather than claiming 'never'.

## Work and review
Planned commits: implementation/tests, then build/hardware evidence.
Current: implementation in progress; no tests/build/deployment yet.
Active skill .agents/skills/hdae-development/SKILL.md; reload after context shift.
