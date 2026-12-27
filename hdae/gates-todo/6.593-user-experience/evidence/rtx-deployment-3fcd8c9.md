# RTX deployment, 2026-12-25

Owner explicitly requested deployment of the current branch. Built the clean
`improve/user-experience` tip `3fcd8c9179e0` captured at request time. Subsequent
concurrent edits were not included or altered. No push, merge or gate closure.

Rocky AArch64 RPM build and source/payload/architecture/helper-mode verification
passed. Local `make rpm-check` passed. Existing gate regression evidence applies
to this source; this deployment did not rerun hardware interaction tests.

Artifacts retained in the local Outpost checkout:

- `outpost-0.1.0-0.1.git3fcd8c9179e0.el10.aarch64.rpm`
  SHA256 `fc0a955e395ff6e0a63bb073519f71d0598fa579244ac05a39875f6a43798c32`
- `outpost-0.1.0-0.1.git3fcd8c9179e0.el10.src.rpm`
  SHA256 `40ac3418109fb313e80a2d9f4ddf63341f3c84be53bb305cc4058754b3488b53`

Installed on `gmk@192.168.0.151` after transfer checksum verification. DNF
transaction changed only Outpost (downgrade verb required by Git-hash ordering).
`rpm -V outpost` clean. After advance notice, restarted
`outpost-login-manager` at 23:41:09 UTC; active/running, NRestarts=0. Running
compositor PID 222416 matched `/usr/local/bin/outpost-compositor` byte for byte.
Direct framebuffer 2880x1800, Wayland socket wayland-1, native greeter launched.
Five-second CPU sample 0.0%. No reboot; Spark10 kernel retained.

Previous RPM git57174d25ad6d remains on the laptop alongside the new package in
`/home/gmk/outpost-enablement/outpost-resume-rpms/` for rollback.
Builder source/log retained at `/home/outpost/ux-deploy-3fcd8c9` and
`/home/outpost/ux-deploy-3fcd8c9.log` in the Rocky build VM.

Physical shortcuts and on-screen motion still require owner validation; this
deployment does not establish suspend/resume or AMD hardware acceptance.
Next: log in and review the deployed candidate. Active skill is
`.agents/skills/hdae-development/SKILL.md`; reload after context shifts.
