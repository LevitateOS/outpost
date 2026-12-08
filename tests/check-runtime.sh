#!/bin/sh
set -eu

project_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)
cd "$project_root"

cargo test --manifest-path crates/outpost-core/Cargo.toml --locked
cargo clippy --manifest-path crates/outpost-core/Cargo.toml --locked -- -D warnings
cargo test --manifest-path crates/outpost-tokens/Cargo.toml --locked
cargo clippy --manifest-path crates/outpost-tokens/Cargo.toml --locked -- -D warnings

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

printf '%s\n' 'Outpost Gate 4 production runtime contract passed'
