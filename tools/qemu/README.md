# Rocky Linux QEMU test laboratory

Until the Gate 3 session lands, `make qemu-test` is the Gate 2 Linux test and
review entry point. It:

1. downloads and verifies the pinned Rocky Linux 10.3 AArch64 GenericCloud
   image;
2. prepares and caches a reusable Rocky desktop base with pristine distribution
   GTK 4 packages and upstream Rust;
3. creates a new copy-on-write overlay for every run;
4. copies the current checkout and its local Git metadata into that disposable
   guest so repository contract checks run against the exact branch state;
5. runs the foundation and Gate 2 checks and builds the GTK prototype in Rocky;
6. starts GNOME with the `outpost` test user automatically logged in; and
7. launches the Gate 2 prototype from that user's desktop session.

This proves the native GTK prototype on Rocky Linux under a Wayland session,
but GNOME/Mutter is still the compositor. It does not claim to boot Outpost.
Gate 3 changes this same entry point to boot the Smithay-based Outpost session
directly.

Closing QEMU or pressing `Ctrl-C` destroys the test overlay. The downloaded
cloud image, VM-only SSH key, and prepared base remain under
`.cache/outpost-qemu/` and are ignored by Git. A provisioning-script or source
image change invalidates the prepared base automatically.

## Host requirements

The supported reference host is an Apple Silicon Mac with Homebrew QEMU:

```sh
brew install qemu
make qemu-check
make qemu-test
```

The target also supports an AArch64 Linux host with QEMU, AArch64 UEFI firmware,
an ISO creation tool, `ssh`, and `rsync`. It uses KVM when available and TCG
otherwise. On Linux, set `OUTPOST_QEMU_DISPLAY` if the QEMU build does not offer
the default GTK display backend.

Useful overrides are:

- `OUTPOST_QEMU_SSH_PORT` (default `2222`)
- `OUTPOST_QEMU_CPUS` (default `4`)
- `OUTPOST_QEMU_MEMORY` in MiB (default `8192`)
- `OUTPOST_QEMU_DISK_SIZE` (default `40G`)
- `OUTPOST_QEMU_ACCEL` (`hvf`, `kvm`, or `tcg`)
- `OUTPOST_QEMU_DISPLAY` (default `cocoa` on macOS, `gtk` elsewhere)
- `OUTPOST_QEMU_FIRMWARE` (explicit AArch64 UEFI firmware path)
- `OUTPOST_QEMU_CACHE_DIR` (downloaded and prepared image location)

The cached image is a test laboratory input, not a Gate 3 dependency or
performance decision. Gate 3 still owns the production Smithay stack, exact
dependency selection, real-client workload, and performance budgets.
