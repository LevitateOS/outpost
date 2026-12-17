#!/bin/sh
set -eu

project_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)
cd "$project_root"

test -s applications/minesweeper/Cargo.toml
test -s applications/minesweeper/Cargo.lock
test -s applications/minesweeper/data/org.resf.Outpost.Minesweeper.desktop
grep -q '^Name=Minesweeper$' applications/minesweeper/data/org.resf.Outpost.Minesweeper.desktop
grep -q '^Icon=outpost-minesweeper$' applications/minesweeper/data/org.resf.Outpost.Minesweeper.desktop
grep -q '^X-Outpost-Application-ID=minesweeper$' applications/minesweeper/data/org.resf.Outpost.Minesweeper.desktop
test -s crates/outpost-shell/resources/icons/scalable/apps/outpost-minesweeper.svg
grep -Fq 'data-icon-system="outpost-applications"' crates/outpost-shell/resources/icons/scalable/apps/outpost-minesweeper.svg
grep -Fq 'id: "minesweeper"' crates/outpost-shell/src/workflows.rs
grep -Fq '"minesweeper" => Some(Self::Minesweeper)' crates/outpost-compositor/src/main.rs
grep -Fq 'ApplicationLaunch::Minesweeper => Command::new("outpost-minesweeper")' crates/outpost-workspace/src/bin/outpost-workspace-supervisor.rs
grep -Fq '.game-toolbar switch:checked' applications/minesweeper/src/ui.rs
grep -Fq 'gtk::STYLE_PROVIDER_PRIORITY_USER + 1' applications/minesweeper/src/ui.rs

if grep -RniE --include='Cargo.toml' --include='*.rs' 'webkit|webview|html.*renderer|rand[[:space:]]*=' applications/minesweeper >/dev/null; then
    printf '%s\n' 'minesweeper check failed: non-native renderer or external RNG dependency found' >&2
    exit 1
fi

cargo fmt --manifest-path applications/minesweeper/Cargo.toml -- --check
cargo test --offline --manifest-path applications/minesweeper/Cargo.toml --locked
cargo clippy --offline --manifest-path applications/minesweeper/Cargo.toml --locked --all-targets -- -D warnings
git diff --check
