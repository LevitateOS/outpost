#!/bin/sh
set -eu

project_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)
cd "$project_root"

fail() {
    printf 'experience check failed: %s\n' "$1" >&2
    exit 1
}

for required in \
    design/EXPERIENCE.md design/TILING.md design/COMPONENTS.md design/TOKENS.md \
    prototypes/experience-model/Cargo.toml \
    prototypes/experience-model/src/lib.rs \
    prototypes/experience-gtk/Cargo.toml \
    prototypes/experience-gtk/assets/DejaVuSans.ttf \
    prototypes/experience-gtk/assets/DejaVuSans-Bold.ttf \
    prototypes/experience-gtk/assets/LICENSE \
    prototypes/experience-gtk/src/main.rs \
    prototypes/experience-gtk/src/tokens.rs; do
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
for state in Normal Empty Active Offline Modal Error Recovery; do
    grep -Fq "| $state |" design/EXPERIENCE.md ||
        fail "state matrix lacks $state"
done
for component in 'Rail item' 'Workspace viewport' 'Segmented choice' 'Status strip' 'Modal'; do
    grep -Fq "| $component |" design/COMPONENTS.md ||
        fail "component gallery lacks $component"
done
for behavior in Tiled Floating 'Click focus' 'Pointer focus' 'Reduced motion'; do
    grep -Fq "\"$behavior\"" prototypes/experience-gtk/src/main.rs ||
        fail "interactive prototype lacks $behavior control"
done

if grep -REn --include='*.rs' '#[0-9a-fA-F]{3,8}' \
    prototypes/experience-gtk/src | grep -v '/tokens.rs:' >/dev/null; then
    fail 'raw product color found outside the semantic token source'
fi
if grep -REn --include='*.rs' 'Color\(' prototypes/experience-gtk/src |
    grep -v '/tokens.rs:' >/dev/null; then
    fail 'private product color found outside the semantic token source'
fi
grep -Fq 'paint_surface(context, &frame, viewport)' \
    prototypes/experience-gtk/src/main.rs ||
    fail 'Overview does not sample the authoritative Workspace framebuffer'
grep -Fq 'include_bytes!("../assets/DejaVuSans.ttf")' \
    prototypes/experience-gtk/src/main.rs ||
    fail 'renderer does not use the pinned regular font'
grep -Fq 'HintStyle::None' prototypes/experience-gtk/src/main.rs ||
    fail 'renderer does not disable platform font hinting'

cargo test --manifest-path prototypes/experience-model/Cargo.toml --locked
cargo clippy --manifest-path prototypes/experience-model/Cargo.toml \
    --locked --all-targets -- -D warnings

if pkg-config --exists gtk4; then
    cargo check --manifest-path prototypes/experience-gtk/Cargo.toml --locked
    cargo clippy --manifest-path prototypes/experience-gtk/Cargo.toml \
        --locked --all-targets -- -D warnings

    reference_dir=$(mktemp -d "${TMPDIR:-/tmp}/outpost-references.XXXXXX") ||
        fail 'could not create reference verification directory'
    cleanup_references() {
        find "$reference_dir" -type f -delete
        rmdir "$reference_dir"
    }
    trap cleanup_references 0 HUP INT TERM
    cargo run --manifest-path prototypes/experience-gtk/Cargo.toml \
        --locked -- --export "$reference_dir"
    reference_count=$(find design/canonical -maxdepth 1 -type f -name '*.png' |
        wc -l | tr -d ' ')
    test "$reference_count" = 8 ||
        fail "expected 8 canonical references, found $reference_count"
    for reference in design/canonical/*.png; do
        generated="$reference_dir/${reference##*/}"
        test -f "$generated" || fail "export omitted ${reference##*/}"
    done
    cargo run --manifest-path prototypes/experience-gtk/Cargo.toml \
        --locked -- --compare design/canonical "$reference_dir"
else
    printf '%s\n' 'GTK 4 unavailable; native prototype compile not run' >&2
    exit 1
fi

printf 'Outpost experience contract passed\n'
