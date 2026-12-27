# Outpost

Outpost is a native, enterprise-first Linux desktop and workstation environment
for Rocky Linux. It is designed to be beautiful, lightweight, fast, clean, and
simple while making security, compliance, recovery, and centralized management
part of the desktop itself.

**What do you get when you cross container isolation with a desktop
environment?** Outpost Workspaces.

Each Workspace is both a familiar collection of applications and windows and
one containerized isolation domain. Users work with desktops, applications, and
files while Outpost enforces the underlying filesystem, process, network,
device, privilege, persistence, and sharing boundaries.

## Outpost in action

![Outpost Overview showing two live Workspaces](docs/images/outpost-overview.png)

The live Overview presents each running Workspace as a continuously updated
spatial view, with direct access to search, settings, power, and Workspace
creation.

| Selected Workspace | Live applications |
| --- | --- |
| ![A selected Outpost Workspace in Overview](docs/images/outpost-workspace-overview.png) | ![Outpost Overview showing applications running inside a Workspace](docs/images/outpost-live-workspaces.png) |
| Select a Workspace to enter it or manage its settings and lifecycle. | Running applications remain visible and active while Overview is open. |

| Applications | Global Settings |
| --- | --- |
| ![Outpost application launcher](docs/images/outpost-applications.png) | ![Outpost Global Settings](docs/images/outpost-global-settings.png) |
| Search, organize, favorite, and launch installed applications. | A cohesive control surface for desktop, security, and policy settings. |

## Why Outpost

Enterprise desktops should not force users to choose between a delightful
experience and a manageable, secure system. Outpost brings both together:

- **A complete native desktop.** A Rust and Smithay Wayland compositor, GTK 4
  shell, login manager, design system, applications, and packaging form one
  coherent product rather than a management layer over another desktop.
- **Continuously live Workspaces.** Overview shows the actual running
  framebuffer for every Workspace, never a screenshot, reconstruction, or
  suspended substitute.
- **Container-based separation.** Host Access, Ephemeral, and Sandboxed
  Workspaces provide clear choices for normal work, disposable experimentation,
  untrusted applications, and agentic workloads.
- **Enterprise security.** Outpost runs with SELinux enforcing and has been
  verified through targeted, full MLS, RHEL 10 DISA STIG, and STIG with GUI
  lifecycle matrices on Rocky Linux 10.3.
- **Understandable management.** Administrators can provide defaults or
  restrict specific capabilities. Users retain control unless a choice is
  explicitly restricted, and the interface explains the effective result.
- **A delightful daily environment.** Tiled and floating window management,
  an adaptive side rail, light and dark appearance, Global and Workspace
  settings, live spatial Overview, notifications, secure locking, playful
  screensavers, and first-party applications share one visual language.

## Workspaces

| Profile | Intended use | Persistence | Host relationship |
| --- | --- | --- | --- |
| **Host Access** | Normal trusted work | Normal host persistence | Uses the signed-in user's host environment |
| **Ephemeral** | Development, testing, and experimentation | Changes disappear except explicit writable shares | Presents the host through a disposable writable overlay |
| **Sandboxed** | Untrusted applications and bounded agent work | Private changes disappear except explicit writable shares | Uses a read-only private root and constrained resource views |

Every application and descendant process inherits its Workspace boundary.
Networking, root escalation, and host-folder shares are explicit. Cross-
Workspace access is attributable rather than ambient.

This model is particularly useful for agentic workloads. An agent can receive
a source tree and controlled network access without receiving the user's home
directory, raw credentials, unrelated devices, other Workspaces, or host root
authority. The same boundary can limit a conferencing environment to selected
files, camera, microphone, screen sharing, and network access.

## Security, compliance, and management

Outpost treats security controls as product behavior:

- SELinux policy remains owned by Rocky Linux and the organization. Outpost
  preserves administrator-assigned users, roles, types, levels, and categories
  and fails closed when a requested context is unavailable or denied.
- Disposable verification systems exercise targeted enforcing, full MLS, and
  the RHEL 10 DISA STIG and STIG with GUI profiles across login, Workspace
  startup, logout, denial, recovery, lockout, audit, service hardening, and
  reboot.
- Root-owned machine policy may remove authority for privilege, devices, media,
  persistence, software, services, networking, remote access, appearance, and
  other desktop capabilities. It cannot silently grant additional authority.
- Effective policy and denials are visible and attributable. Passing the
  Outpost matrices demonstrates compatibility with the tested hardened
  environments; it does not certify an entire operating-system deployment.

See [Managing Outpost](docs/MANAGING-OUTPOST.md) for the security and policy
model and [Desktop capability checklist](docs/DESKTOP-CHECKLIST.md) for the
broader product target.

## Project status

Outpost is under active development and is already usable as a daily desktop in
its qualified environments. Publicly distributed and signed packages are being
prepared. Until the release repository is available, contributors and
evaluators can build development RPMs or use the disposable Rocky Linux QEMU
laboratory.

The project has not completed a dedicated security audit. SELinux, STIG,
isolation, denial-path, and recovery evidence establish specific tested
properties, not an assurance that the codebase contains no exploitable defects.

## Build and evaluate

From the repository root on Rocky Linux 10:

```sh
sudo dnf install rpm-build dnf-plugins-core
sudo dnf builddep packaging/outpost.spec
make rpm       # binary RPM + vendored source RPM
# Or, to prepare sources without compiling the desktop:
make srpm      # vendored source RPM only
```

Use a clean, committed checkout and Rust/Cargo 1.92 or newer. Both targets
write RPMs to the repository root; neither installs Outpost. Initial source
vendoring needs network access. See [RPM prerequisites and offline
rebuilds](packaging/README.md) for repository setup and source-only requirements.
On macOS, use `make qemu-rpm` to build in a Rocky Linux VM.
Run `make help` for the packaging commands and documentation links.

The cleanest end-to-end evaluation builds an RPM, installs it into a fresh Rocky
Linux 10 virtual machine, boots the Outpost Login Manager, authenticates, and
checks the live desktop:

```sh
make qemu-rpm-test
```

For a bounded headless startup check:

```sh
OUTPOST_QEMU_RPM_TEST_HEADLESS=1 make qemu-rpm-test
```

Read [Building Outpost RPMs](packaging/README.md) before installing a local
build. Development packages are unsigned and are not a public release.

## Contributing

Outpost is intended to become a community-built enterprise desktop. The product
architecture, major security boundaries, and testing laboratory are in place,
and contributions are welcome.

The best contribution is usually an issue or request for enhancement that
describes the problem, desired behavior, constraints, and evidence of success.
Please coordinate before preparing a substantial pull request. Pull requests
require considerably more maintainer time to understand and validate across
architecture, security, user experience, packaging, and Rocky Linux runtime
behavior. Small fixes and previously agreed work may be submitted as focused
pull requests.

Start with [Contributing to Outpost](CONTRIBUTING.md),
[Developing Outpost](docs/DEVELOPING-OUTPOST.md), the
[documentation index](docs/README.md), and the
[engineering contract](docs/ENGINEERING-CONTRACT.md).

## License

Outpost's original code, documentation, artwork, and other original materials
are licensed under the [Apache License, Version 2.0](LICENSE). Third-party
software and assets retain their existing terms; see
[Third-party notices](THIRD-PARTY-NOTICES.md).

## Documentation

- [Using Outpost](docs/USING-OUTPOST.md)
- [Managing Outpost](docs/MANAGING-OUTPOST.md)
- [Developing Outpost](docs/DEVELOPING-OUTPOST.md)
- [Contributing to Outpost](CONTRIBUTING.md)
- [Complete documentation index](docs/README.md)
- [Product intent](hdae/PROJECT.md)
- [Architecture and invariants](hdae/ARCHITECTURE.md)
- [Current engineering status](hdae/STATUS.md)
