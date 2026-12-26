# Building Outpost RPMs

Run from a clean committed checkout:

```
make rpm       # native Linux build (Rocky Linux 10)
make qemu-rpm  # isolated Rocky Linux 10 AArch64 guest, including on Apple Silicon
make qemu-rpm-test # rebuild, then install in a separate clean Rocky VM
```

`rpm` and `qemu-rpm` create `outpost-*.src.rpm` and `outpost-*.ARCH.rpm` in the project
root. The single binary package includes the desktop, OLM, isolation helpers,
wallpapers and bundled apps. RPMs and build directories are ignored by Git.
Do not force-add them. Sources come from the committed Git tree; untracked or
uncommitted work is not silently packaged. The release includes the commit ID.

Native prerequisites:

```
sudo dnf install rpm-build dnf-plugins-core
sudo dnf builddep packaging/outpost.spec
make rpm
```

Enable Rocky CRB and EPEL as needed for the existing desktop dependencies.
Cargo and Rust must be at least 1.92 to support the locked GTK dependencies.
The RPM guest uses Rocky’s packaged Rust tools. Successful builds inspect source
contents, payload inventory, architecture and the privileged helper mode before
copying RPMs into the project root.
Source preparation downloads and vendors
all locked Cargo dependencies. The SRPM includes those sources and can be rebuilt
without Cargo network access using `rpmbuild --rebuild outpost-*.src.rpm` after
installing its build dependencies. Native builds do not run sudo themselves.

`make qemu-rpm` uses the existing verified Rocky image/prepared-base cache and
an ephemeral headless overlay. It installs RPM build prerequisites only in the
guest, invokes the same `make rpm`, retrieves both RPMs, and discards the overlay.
It does not install Outpost or start a desktop. Host prerequisites and overrides
are described in `tools/qemu/README.md`. A running review VM is not reused;
choose another `OUTPOST_QEMU_SSH_PORT` if needed. The build log remains at
`.cache/outpost-rpm/qemu-build.log`. Native staging remains under
`.cache/outpost-rpm/build.*`; remove those directories manually when no build
is running. Nothing under the live system root is touched during staging.

The package retains the current `/usr/local/bin` and `/usr/local/sbin` runtime
contracts; moving those paths is separate work. The systemd unit is installed
under `/usr/lib/systemd/system`. Administrator configuration is marked
`%config(noreplace)`. Installation creates the greeter account and applies the
existing SELinux policy, refreshes desktop associations, disables GDM, enables
Outpost Login Manager as `display-manager.service`, and selects graphical boot.
It does not stop an active GDM session or restart a running Outpost session;
the new selection takes effect at the next boot. Uninstallation does not
automatically re-enable GDM. RPMs are unsigned local development
artifacts, not a release or repository publication.

Outpost's original code, documentation and assets are licensed under the
Apache License, Version 2.0. Third-party assets retain their existing terms.
The spec records the Apache-2.0 and CC-BY-4.0 content installed in the binary
RPM together with the MIT, ISC, Zlib, Unicode-3.0 and Apache-2.0 with LLVM
exception terms present in statically linked Rust dependencies. The source
archive retains every vendored dependency license, and the binary RPM installs
those license and notice files under `/usr/share/licenses/outpost/vendor/`.

Run `make rpm-check` for staging, source inventory, mode and ignore-rule checks.

`make qemu-rpm-test` accepts uncommitted edits, always rebuilds the source and
binary RPMs, and installs in a separate raw-cloud-image VM. It does not reuse the
build VM or the prepared desktop base for installation. See
[QEMU laboratory](../tools/qemu/README.md#clean-rpm-installation) for review and
headless startup verification.
