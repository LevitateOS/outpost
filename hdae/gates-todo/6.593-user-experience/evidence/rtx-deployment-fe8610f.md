# RTX deployment: fe8610f

Owner requested improve/user-experience commit
`fe8610f36af57b832670808cc9540f50a024da7e`. Built its exact Git archive in the
Rocky AArch64 VM at `/home/outpost/deploy-fe8610f`; log retained at
`/home/outpost/deploy-fe8610f.log`. RPM source/payload/architecture/helper-mode
verification passed. Existing recorded regressions were not rerun in this
deployment-only task.

Artifacts retained in the local Outpost checkout:

- `outpost-0.1.0-0.1.gitfe8610f36af5.el10.aarch64.rpm`
  SHA256 `0aa0affcdf740e41c520d8787e58661c4adae54870a979a1116c5f1e2d5e09c3`
- `outpost-0.1.0-0.1.gitfe8610f36af5.el10.src.rpm`
  SHA256 `cebd3b6bb2fecd467093c5a612734d8691c666b3147c08c916444f9ad82560e0`

Remote checksum matched. DNF upgraded only Outpost on 192.168.0.151;
`rpm -V outpost` clean. Previous bf11049 RPM retained alongside the new package
at `/home/gmk/outpost-enablement/outpost-resume-rpms/` for rollback.

After advance notice, restarted Outpost at approximately 2026-12-26 03:43:48 UTC.
Login manager active/running, NRestarts=0. Compositor PID 234647 matched the
installed executable byte for byte. NVIDIA RTX Spark selected, journal confirms
`GPU desktop composition enabled on display device`. Greeter launched at
2880x1800; wayland-1 active. No EGLImage failure or CPU fallback observed during
startup. No reboot; Spark10 kernel unchanged.

Next: owner reviews idle timers and hot corners. Physical DPMS and suspend/wake
remain untested in this deployment; no gate acceptance implied. No push/merge.
Active skill `.agents/skills/hdae-development/SKILL.md`; reload after context shifts.
