# RTX deployment: db1f83a

Owner explicitly requested improve/user-experience commit
`db1f83a8afabf38df74eba39768a82a6b49164da`. Built its exact Git archive in the
Rocky AArch64 VM at `/home/outpost/deploy-db1f83a`; build log retained at
`/home/outpost/deploy-db1f83a.log`. RPM source, payload, architecture and helper
modes verified. Existing gate regression evidence was not rerun in this
deployment-only task.

Artifacts retained in the local Outpost checkout:

- `outpost-0.1.0-0.1.gitdb1f83a8afab.el10.aarch64.rpm`
  SHA256 `0ff957f1bb30c6e2560c8a88e5ac587a35cbd4d27244b95ed7bc1e8a8f8b3a3a`
- `outpost-0.1.0-0.1.gitdb1f83a8afab.el10.src.rpm`
  SHA256 `65f9c00c9eda935040e456c37df1116a510b2d50cc5f35784d1e1efc5b429d91`

Transferred to 192.168.0.151, verified checksum, upgraded only Outpost.
`rpm -V outpost` clean. Previous ad88c73 RPM remains alongside the new package
at `/home/gmk/outpost-enablement/outpost-resume-rpms/` for rollback.

After advance notice, restarted Outpost at 2026-12-26 00:55:02 UTC. Greeter
started at 2880x1800; NVIDIA renderer selected and journal confirmed
`GPU desktop composition enabled on display device`. No EGLImage failure or
CPU fallback observed in this startup. Owner logged in at 00:55:11 UTC; the
authenticated compositor PID 228309 also reported GPU composition enabled and
matched `/usr/local/bin/outpost-compositor` byte for byte. Login manager
active/running, NRestarts=0. No reboot; Spark10 kernel unchanged.

Incidental libinput touch-jump warnings appeared during user interaction;
recorded only, not investigated under the deployment request.

This verifies deployment and GPU initialization in both sessions, not complete
presentation quality, Solar pacing or suspend/resume acceptance. Next: owner
visual review. Gate remains open; no push/merge. Active skill:
`.agents/skills/hdae-development/SKILL.md`; reload after context shifts.
