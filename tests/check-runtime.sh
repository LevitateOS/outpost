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

printf '%s\n' 'Outpost Gate 4 production runtime contract passed'
