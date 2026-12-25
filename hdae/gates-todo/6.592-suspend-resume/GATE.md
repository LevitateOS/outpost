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

## Implementation checkpoint
Commits 3a710fe and 57174d2 add seat pause/activate handling with libinput
suspend/resume and DRM restoration; a one-second missing-flip deadline and
bounded modeset retry; blocked-output scheduling that ignores expired animation
deadlines. Buffers remain protected on failed modeset. Inactive seats never
modeset, including destructor cleanup. Six deterministic recovery tests pass.

Rocky build VM: SSH outpost@127.0.0.1:2222, key from original checkout
.cache/outpost-qemu/outpost-qemu-ed25519. Isolated /home/outpost/resume-src and
/home/outpost/resume-target; do not modify /home/outpost/src (other work).
Focused tests 6/6 pass; strict all-target Clippy passes. Host RPM checks pass.
Full debug suite still running long cosmic tests: /home/outpost/resume-test.log.
RPM build: /home/outpost/resume-rpm.log and .exit; source archive
/home/outpost/resume-release.tar from 57174d25ad6d. Build in
resume-src/.cache/outpost-rpm/build.cpMeKi. No laptop deployment yet.
Next: complete tests/RPM, preserve installed e0198f6ae6f7 fallback, install
combined package on 192.168.0.151, notify before greeter restart and sleep tests.
Physical display/input confirmation and no spin are mandatory. Do not infer
successful desktop resume from SSH/CUDA alone. Never promise overnight reliability
from shorter tests. Owner asked to include existing branch fixes in final PR.

## Ready for hardware validation
Full release suite passed: 219 passed, 0 failed, 4 existing manual tests ignored,
18.64 seconds. Six targeted recovery tests passed in debug mode. Strict Clippy
all-targets passed. The initial full debug suite was intentionally interrupted
(SIGTERM) because graphics tests were disproportionately slow; do not count
that run as a pass. It was superseded by the complete release suite.

RPM 0.1.git57174d25ad6d built successfully, with source/payload/architecture/helper
mode checks passing. Both RPMs are retained in this worktree (ignored); logs in
.cache/outpost-rpm/resume-evidence. Binary SHA256:
4fa7048e3aa61526331a3ff0983eb7102ea3f83610cfbcf73628cc8062b39ea8.
Source SHA256:
eba9e8f34c72aeacd45ce5b649a849def77cd408485802b9964ff18d4bf4c793.
Binary staged and checksum verified on laptop in
/home/gmk/outpost-enablement/outpost-resume-rpms/, alongside the retained
installed e0198f6ae6f7 fallback RPM. dnf --assumeno downgrade previews changing
only Outpost (Git-hash ordering requires downgrade despite newer source).
No laptop installation or session restart has occurred for this change.

Owner has an authenticated local session. Async question asks them to save work
and log out before installation/restart and sleep testing; reply pending.
Next: on confirmation, install exact staged RPM, verify package and executable,
notify and restart OLM, then test repeated short/long lid and button wakes with
physical display/input checks plus bounded CPU, unchanged boot/compositor PID,
and logs of restoration/no spin. Hardware success is not yet claimed.
Branch includes all original fixes through f2e7018. Final PR is intended, but
review boundary remains before push/merge; nothing pushed or merged here.

## Hardware deployment
Owner explicitly authorized redeployment and will return to validate. Installed
outpost-0.1.0-0.1.git57174d25ad6d.el10.aarch64 on 192.168.0.151, then restarted
OLM at 2026-12-25 21:54 UTC. rpm -V clean. OLM active, NRestarts=0. New
compositor PID24274 matched /usr/local/bin/outpost-compositor byte-for-byte;
SHA256 6527ab9de244c95a8ebe4083c2d1747e13a4f7fed6468f0dfe25fb5e9f53109a.
Logs confirm 2880x1800 scanout and Wayland socket initialization. A five-second
post-start sample measured 0.0% compositor CPU. Boot ID unchanged; no reboot.
Installation log on host: kernel-backport/logs/outpost-resume-install.txt.
Retained prior RPM remains in outpost-enablement/outpost-resume-rpms.
No suspend test performed after deployment. Owner physical validation and
repeated sleep tests remain pending. Gate remains open, no push or merge.

## PR authorization
Owner explicitly requested submitting the combined PR after deployment. Publish
fix/suspend-resume against main with all remaining branch fixes included. This
authorizes branch push and PR creation, not merge or gate closure. Physical
post-deployment sleep/resume validation remains pending and must be stated in
PR evidence. Refreshed main is 6721470 (PR25 merge); merge-tree reports no
conflicts. Earlier settings changes already merged in PR25 are excluded from
the new PR diff automatically.

PR opened: https://github.com/gmkurtzer/outpost/pull/26
Combined branch pushed under explicit owner authorization. Not merged;
hardware sleep/resume validation and gate acceptance remain pending.
