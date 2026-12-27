# Developing Outpost

Outpost is a native Rust, Smithay, Wayland, and GTK 4 project targeting Rocky
Linux 10. Contributors should preserve the small architecture: one
authoritative Workspace scene, one live rendering path, one shared design
system, and one attributable isolation domain per Workspace.

Read the [engineering contract](ENGINEERING-CONTRACT.md) and
[architecture](../hdae/ARCHITECTURE.md) before changing a subsystem boundary.

## Repository map

- `crates/outpost-compositor/` owns Wayland, rendering, input, Overview, and
  Workspace scene integration.
- `crates/outpost-shell/` owns native GTK shell surfaces and workflows.
- `crates/outpost-login-manager/` and `crates/outpost-greeter/` own
  authentication and session lifecycle.
- `crates/outpost-workspace/` owns Workspace supervision and isolation.
- `crates/outpost-platform/` owns bounded platform integration.
- `crates/outpost-tokens/` owns shared visual tokens.
- `applications/` contains first-party applications.
- `platform/` contains installed policy, PAM, systemd, and platform files.
- `packaging/` contains the RPM specification and build support.
- `tools/qemu/` contains the disposable Rocky Linux laboratory.
- `hdae/` contains product, architecture, gate, status, and evidence records.

## Build RPMs

On Rocky Linux 10:

```sh
sudo dnf install rpm-build dnf-plugins-core
sudo dnf builddep packaging/outpost.spec
make rpm
```

On an Apple Silicon Mac or another supported QEMU host:

```sh
make qemu-rpm
```

Both workflows create source and binary RPMs in the repository root without
installing Outpost. To prepare only a vendored source package on Linux:

```sh
make srpm
```

Package from a clean, committed checkout: local edits must be committed first,
and untracked files are not included. Source preparation needs network access
for locked Cargo dependencies; subsequent SRPM compilation uses vendored sources.
Run `make help` for a quick command reference. Read
[Building Outpost RPMs](../packaging/README.md) for source vendoring,
prerequisites, offline rebuilds, and package behavior.

## Run a clean installation

Use a separate clean Rocky cloud image to test package installation and the
complete login path:

```sh
make qemu-rpm-test
```

Use a headless bounded check in automation:

```sh
OUTPOST_QEMU_RPM_TEST_HEADLESS=1 make qemu-rpm-test
```

For iterative visual development, start the disposable development VM with:

```sh
make qemu-test
```

After editing, redeploy into the running VM with:

```sh
make qemu-redeploy
```

Read the [QEMU laboratory guide](../tools/qemu/README.md) for requirements,
ports, caches, lifecycle, and complete verification targets.

## Test proportionally

Run the focused crate or component tests while iterating. Before delivery, run
the aggregate checks appropriate to the changed boundaries. Common targets
include:

```sh
make architecture-check
make qemu-check
make rpm-check
```

Use `make qemu-verify` when the complete disposable runtime, performance,
failure, and recovery matrix is required. Native GTK visual behavior and
subjective composition still require review in the running desktop.

## Contribution workflow

The preferred contribution is an issue or request for enhancement. Begin there
before writing a substantial feature, architectural change, or behavioral
patch. State:

- the user or administrator problem;
- the intended observable behavior;
- important constraints and non-goals;
- positive and negative evidence of success; and
- the affected security, compatibility, or operational boundaries.

Aligning those points before implementation avoids pull requests that force
maintainers to reconstruct product intent and then repeat broad validation.
Pull requests generally require more maintainer time than a clear issue or RFE.
Small fixes and previously agreed work may begin as focused pull requests. Keep
unrelated changes separate, add deterministic regressions for behavior, and
include the commands and runtime evidence used for verification. All commits
must carry a Developer Certificate of Origin sign-off created with
`git commit -s`.

See [Contributing to Outpost](../CONTRIBUTING.md) for the complete contribution
and licensing terms.

## HDAE project records

Outpost uses Human-Directed Agentic Engineering. The human owns product intent,
architecture, constraints, risk, and acceptance. Agents may iterate inside an
approved gate, but tests alone do not replace a required human checkpoint.

- [Product intent](../hdae/PROJECT.md)
- [Architecture](../hdae/ARCHITECTURE.md)
- [Plan](../hdae/PLAN.md)
- [Current status](../hdae/STATUS.md)
- [Accepted gates](../hdae/gates-done/)
