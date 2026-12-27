# RTX deployment: bf11049

Owner requested exact improve/user-experience commit
`bf11049221cdbcadd703d3dfe9426c011c2af324`. Built its Git archive in the Rocky
AArch64 VM at `/home/outpost/deploy-bf11049`; log retained at
`/home/outpost/deploy-bf11049.log`. Source/payload/architecture/helper-mode
verification passed. Existing recorded regression results apply; this task did
not repeat the test suite or claim visual smoothness acceptance.

Artifacts retained in the local Outpost checkout:

- `outpost-0.1.0-0.1.gitbf11049221cd.el10.aarch64.rpm`
  SHA256 `0454ad50a385d00a9e91a5658c16d0a6cb3a47ad2acdbb94aa8af899ffff6196`
- `outpost-0.1.0-0.1.gitbf11049221cd.el10.src.rpm`
  SHA256 `03e38011989c5cf9edb3bef0a1edc4c40324d99ba383b8d1466c99c58d1257d6`

Installed on 192.168.0.151 after checksum verification. DNF changed only Outpost
(downgrade verb required by Git-hash ordering); `rpm -V outpost` clean.
Previous db1f83a RPM retained alongside the replacement at
`/home/gmk/outpost-enablement/outpost-resume-rpms/` for rollback.

After advance notice, restarted Outpost at approximately 2026-12-26 01:17:51 UTC.
Login manager active, NRestarts=0. Compositor PID 230355 matched the installed
binary byte for byte. NVIDIA RTX Spark selected; journal confirmed
`GPU desktop composition enabled on display device`. Greeter launched at
2880x1800 with wayland-1 active. No EGLImage failure or CPU fallback observed in
startup. No reboot; Spark10 kernel unchanged.

Next: owner reviews Sun projection and motion in the signed-in session. Gate
remains open; live unique-frame pacing and visual acceptance are not established
by startup checks. No push or merge. Active skill:
`.agents/skills/hdae-development/SKILL.md`; reload after context shifts.
