# RTX deployment: fb10ada

Owner requested exact improve/user-experience commit
`fb10ada59032518b2ced04d11d5ab29eb3616040`. Built its Git archive in the Rocky
AArch64 VM at `/home/outpost/deploy-fb10ada`; log retained at
`/home/outpost/deploy-fb10ada.log`. RPM source/payload/architecture/helper-mode
verification passed. Existing recorded regression tests were not repeated in
this deployment-only task.

Artifacts retained in the local Outpost checkout:

- `outpost-0.1.0-0.1.gitfb10ada59032.el10.aarch64.rpm`
  SHA256 `4325451a3721636f225eba7694df42e40825a62de2ac341d961f42d2a4b9046e`
- `outpost-0.1.0-0.1.gitfb10ada59032.el10.src.rpm`
  SHA256 `88067922e896dee55f2399771c76c5ae9ca4640ed16f35bc7270ea12774aad05`

Build-space maintenance removed only the obsolete generated directory
`/home/outpost/deploy-ad88c73/.cache/outpost-rpm/build.yHnjKC` after checking
that its source and binary RPMs remained retained outside it. Prior packages
were preserved, including local copies.

Remote checksum matched. DNF changed only Outpost on 192.168.0.151 (downgrade
verb required by Git-hash ordering). `rpm -V outpost` clean. Previous fe8610f
RPM retained alongside the replacement at
`/home/gmk/outpost-enablement/outpost-resume-rpms/` for rollback.

After advance notice, restarted Outpost at approximately 2026-12-26 03:59:13 UTC.
Login manager active/running, NRestarts=0. Compositor PID 237297 matched the
installed binary byte for byte. NVIDIA RTX Spark selected; journal confirms
`GPU desktop composition enabled on display device`. Greeter launched at
2880x1800; wayland-1 active. No EGLImage failure or CPU fallback observed in
startup. No reboot; Spark10 kernel unchanged.

Next: user signs in for coordinated suspend/wake validation of session survival
and lock protection. No suspend was performed by this deployment task; hardware
recovery is not yet established. Gate remains open; no push/merge. Active skill:
`.agents/skills/hdae-development/SKILL.md`; reload after context shifts.
