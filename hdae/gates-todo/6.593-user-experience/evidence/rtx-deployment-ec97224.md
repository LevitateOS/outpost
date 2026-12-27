# RTX deployment: ec97224

Owner requested exact improve/user-experience commit
`ec972248183f1a6172c3af8b294b0d54aaaac950`. Built its Git archive in the Rocky
AArch64 VM at `/home/outpost/deploy-ec97224`; log retained at
`/home/outpost/deploy-ec97224.log`. Later branch commits were not included.
RPM source/payload/architecture/helper-mode verification passed. Archive
extraction emitted future-timestamp warnings due to VM clock skew; build passed.
Existing recorded regressions were not repeated in this deployment-only task.

Artifacts retained in the local Outpost checkout:

- `outpost-0.1.0-0.1.gitec972248183f.el10.aarch64.rpm`
  SHA256 `2153a9f957ffda90e7450ef71c2b4f55ed44f540ebad72b03db3ac864164dc02`
- `outpost-0.1.0-0.1.gitec972248183f.el10.src.rpm`
  SHA256 `329f7e2f0bff0fa47656eb78858b77f333f6108fa94a1736394333e33484a79d`

Freed builder space by removing obsolete generated build directories for
db1f83a (build.nH1hkw), bf11049 (build.0hBXbJ) and fe8610f (build.AAy8zJ)
after verifying retained source and binary RPMs outside those directories.
All archived RPMs and build logs preserved.

Remote checksum matched. DNF changed only Outpost on 192.168.0.151 (downgrade
verb required by Git-hash ordering). `rpm -V outpost` clean. Previous fb10ada
RPM retained at `/home/gmk/outpost-enablement/outpost-resume-rpms/` for rollback.

After advance notice, restarted Outpost at approximately 2026-12-26 06:15:56 UTC.
Login manager active/running, NRestarts=0. Compositor PID 245302 matched the
installed binary byte for byte. NVIDIA RTX Spark selected; journal confirms
`GPU desktop composition enabled on display device`. Greeter launched at
2880x1800, wayland-1 active. No EGLImage failure or CPU fallback observed in
startup. No reboot; Spark10 kernel unchanged.

Next: owner visual review of rail, Settings and wallpaper behavior. Startup
verification does not establish visual or suspend/wake acceptance. Gate remains
open; no push/merge. Active skill `.agents/skills/hdae-development/SKILL.md`;
reload after context shifts.
