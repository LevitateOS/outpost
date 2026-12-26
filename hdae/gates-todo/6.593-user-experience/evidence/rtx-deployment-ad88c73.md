# RTX deployment: ad88c73

Owner explicitly requested deploying improve/user-experience commit
`ad88c736d30a199c5908c7e106c2146f98262533`. Exact Git archive built in the
Rocky AArch64 VM at `/home/outpost/deploy-ad88c73`; build log retained at
`/home/outpost/deploy-ad88c73.log`. Source/payload/architecture/helper-mode
verification passed. This deployment used existing recorded regression results;
it did not repeat the complete test suite or physical interaction tests.

Both RPMs retained in the local Outpost checkout:

- `outpost-0.1.0-0.1.gitad88c736d30a.el10.aarch64.rpm`
  SHA256 `5b995a353ccc86939335b3225da41bda63da242cbef11a519cf6b53cf12ff491`
- `outpost-0.1.0-0.1.gitad88c736d30a.el10.src.rpm`
  SHA256 `5d3c98290b6de324112f1e449e447baede052d041cce7b65ef80a8a2e55fbe79`

First transfer connection timed out; subsequent SSH check succeeded and retry
completed. Remote checksum matched. DNF upgraded only Outpost on 192.168.0.151;
`rpm -V outpost` clean. Previous git3fcd8c9179e0 RPM retained alongside the new
RPM at `/home/gmk/outpost-enablement/outpost-resume-rpms/`.

After advance notice, restarted Outpost at 2026-12-26 00:37:00 UTC. Login manager
active/running, NRestarts=0. Compositor PID 224989 matched installed executable
byte for byte. Native greeter launched; direct framebuffer 2880x1800 and
wayland-1 active. No reboot; Spark10 kernel unchanged.

## Hardware result requiring follow-up

Desktop GPU initialization failed on NVIDIA, with working CPU fallback:

```text
desktop GPU selected renderer=NVIDIA RTX Spark N1X (5120-core Blackwell RTX GPU)/PCIe
[GL] GL_INVALID_OPERATION error generated. EGLImage not supported
desktop CPU fallback error=Failed to bind Framebuffer
```

Deployment succeeded, but desktop GPU acceleration is NOT validated or active
in this greeter. No GPU fix was attempted under the deployment-only request.
Next: investigate framebuffer/EGLImage binding on RTX in the optimization
workstream, then repeat hardware validation and owner motion review. Gate stays
open; no push/merge/closure. Active skill:
`.agents/skills/hdae-development/SKILL.md`; reload after context shifts.
