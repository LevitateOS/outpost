#!/bin/sh
set -eu

project_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)
cd "$project_root"

cargo test --manifest-path crates/outpost-core/Cargo.toml --locked
cargo clippy --manifest-path crates/outpost-core/Cargo.toml --locked -- -D warnings
cargo test --manifest-path crates/outpost-tokens/Cargo.toml --locked
cargo clippy --manifest-path crates/outpost-tokens/Cargo.toml --locked -- -D warnings
cargo test --manifest-path crates/outpost-platform/Cargo.toml --locked
cargo clippy --manifest-path crates/outpost-platform/Cargo.toml --locked -- -D warnings
cargo test --manifest-path crates/outpost-workspace/Cargo.toml --locked
cargo clippy --manifest-path crates/outpost-workspace/Cargo.toml --locked -- -D warnings

if [ "$(uname -s)" = Linux ]; then
    cargo build --manifest-path crates/outpost-workspace/Cargo.toml --locked --bins
    python3 tests/workspace-namespace-probe.py \
        crates/outpost-workspace/target/debug/outpost-workspace-launcher
fi

if rg -n --glob Cargo.toml '^\[patch\.|git = |path = .*smithay|vendor' crates prototypes; then
    printf '%s\n' 'Gate 4 dependency audit found a prohibited override' >&2
    exit 1
fi

if rg -n '^source = "git\+' crates/*/Cargo.lock prototypes/*/Cargo.lock; then
    printf '%s\n' 'Gate 4 lockfiles contain a Git dependency' >&2
    exit 1
fi

grep -Fq 'find_popup_root_surface(&popup)' crates/outpost-compositor/src/main.rs || {
    printf '%s\n' 'Gate 4 compositor does not resolve the XDG toplevel popup-grab root' >&2
    exit 1
}
if grep -Fq 'Self::root_surface(surface.wl_surface())' crates/outpost-compositor/src/main.rs; then
    printf '%s\n' 'Gate 4 compositor incorrectly treats a popup as its own grab root' >&2
    exit 1
fi
grep -Fq 'keyboard.set_focus(self, grab.current_grab(), serial)' crates/outpost-compositor/src/main.rs || {
    printf '%s\n' 'Gate 4 popup grab does not transfer keyboard focus to the active popup' >&2
    exit 1
}
grep -Fq 'pointer.has_grab(serial)' crates/outpost-compositor/src/main.rs || {
    printf '%s\n' 'Gate 4 popup grab does not validate the initiating pointer grab' >&2
    exit 1
}

printf '%s\n' 'Outpost Gate 4 production runtime contract passed'
