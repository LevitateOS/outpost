# RTX deployment: Overview footer update

Owner authorized deployment of commit
`b710b7574c123a23fe4f50be6437ccc95b48ab73` on improve/user-experience.
Built exact Git archive in Rocky AArch64 VM at `/home/outpost/deploy-b710b75`;
log `/home/outpost/deploy-b710b75.log`. RPM source/payload/architecture/helper-mode
verification passed. Three footer regression tests and strict Clippy passed in
the preceding implementation task.

Local checkout retains both artifacts:

- `outpost-0.1.0-0.1.gitb710b7574c12.el10.aarch64.rpm`
  SHA256 `b68c70b561df259b0ba91fd1fcbca9420fb22778bfd87bee219813560a72d3b0`
- `outpost-0.1.0-0.1.gitb710b7574c12.el10.src.rpm`
  SHA256 `bc7d236b075c38ed663f6dd4bdb17a0fa2d39cad61801a4ebef25ebf8a310d19`

Removed obsolete generated VM build directories for 3fcd8c9 (build.1lHQWZ),
fb10ada (build.sQeHQb), ec97224 (build.mVxjKW) after confirming source and binary
RPMs retained outside them. Archived RPMs and logs preserved.

Transferred to 192.168.0.151; checksum matched. DNF changed only Outpost
(downgrade verb due to Git-hash ordering). `rpm -V outpost` clean. Previous
ec97224 RPM remains at `/home/gmk/outpost-enablement/outpost-resume-rpms/`.
After advance notice, restarted Outpost at approximately 2026-12-26 06:31:27 UTC.
Login manager active, NRestarts=0. Both greeter and subsequent authenticated
session logged `GPU desktop composition enabled on display device` on NVIDIA.
Output 2880x1800; wayland-1 active. Authenticated compositor PID 247468 matches
installed binary byte for byte. No reboot; Spark10 unchanged.

Next: owner reviews footer hover on the physical desktop. No visual acceptance
or suspend/wake result implied by startup verification. Gate remains open;
no push/merge. Active skill `.agents/skills/hdae-development/SKILL.md`;
reload after context shifts.
