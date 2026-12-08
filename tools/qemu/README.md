# Rocky Linux QEMU test laboratory

`make qemu-test` is the current Gate 4 Linux test and review entry point. It:

1. downloads and verifies the pinned Rocky Linux 10.3 AArch64 GenericCloud
   image;
2. prepares and caches a reusable Rocky base with pristine Rocky/EPEL
   direct-session development packages, GTK 4, and upstream Rust;
3. creates a new copy-on-write overlay for every run;
4. copies the current checkout and its local Git metadata into that disposable
   guest so repository contract checks run against the exact branch state;
5. runs every accepted regression suite and the Gate 4 production checks;
6. builds and installs the pinned Smithay compositor and native GTK 4 shell in
   the production release profile;
7. starts Outpost on `tty1` as the direct DRM/libseat Wayland session; and
8. requires two compositor-owned GTK shell rails, compositor-managed Ptyxis
   and Firefox clients, and the exact two-live-Workspace readiness state before
   reporting the session ready; and
9. exercises the versioned shell controls, live views, fixed performance
   workload, true idle behavior, and forced session recovery.

GNOME/Mutter is not started or present in the runtime chain. The visible
milestone is two real XDG clients rendered into independent authoritative
Workspace framebuffers and sampled side by side in Overview, with libinput
routed through the same card geometry and inverse transform used for rendering.
Gate 4 remains pending until the complete runtime matrix and human checkpoint
are accepted.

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

The cached image is a test laboratory input, not a performance result. Gate 4
still requires the real-client workload and performance budgets before review.
