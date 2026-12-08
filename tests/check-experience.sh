#!/bin/sh
set -eu

project_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)
cd "$project_root"

fail() {
    printf 'experience check failed: %s\n' "$1" >&2
    exit 1
}

for required in \
    design/EXPERIENCE.md design/TILING.md design/COMPONENTS.md \
    prototypes/experience-model/Cargo.toml \
    prototypes/experience-model/src/lib.rs; do
    test -s "$required" || fail "missing or empty $required"
done

for forbidden in Desktop Desktops Summary; do
    if grep -Rnw --include='*.md' --include='*.rs' \
        design/EXPERIENCE.md design/TILING.md design/COMPONENTS.md \
        prototypes/experience-model -e "$forbidden" >/dev/null; then
        fail "current experience uses forbidden term $forbidden"
    fi
done

grep -Fq 'every whole Workspace framebuffer' design/EXPERIENCE.md ||
    fail 'experience contract does not require whole live framebuffer'
grep -Fq 'never rebuilds a Workspace' design/EXPERIENCE.md ||
    fail 'experience contract does not forbid reconstruction'
grep -Fq '50% + 25% + 25%' design/TILING.md ||
    fail 'tiling contract lacks the required three-window layout'

cargo test --manifest-path prototypes/experience-model/Cargo.toml --locked
cargo clippy --manifest-path prototypes/experience-model/Cargo.toml \
    --locked --all-targets -- -D warnings

printf 'Outpost experience contract passed\n'
