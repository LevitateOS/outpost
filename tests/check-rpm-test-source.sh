#!/bin/sh
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)
work=$(mktemp -d)
trap 'rm -rf "$work"' 0 HUP INT TERM
repo="$work/repo"
mkdir "$repo"
git -C "$repo" init -q
git -C "$repo" config user.name 'RPM fixture'
git -C "$repo" config user.email rpm-test@example.invalid
printf 'target/\n*.rpm\n' > "$repo/.gitignore"
printf 'original\n' > "$repo/input"
printf 'delete\n' > "$repo/deleted"
git -C "$repo" add .
git -C "$repo" commit -qm fixture
clean=$(sh "$root/tools/rpm/test-source.sh" "$repo" "$work/clean.tar")
test "$clean" = "0.1.git$(git -C "$repo" rev-parse --short=12 HEAD)"
printf 'staged\n' > "$repo/input"
git -C "$repo" add input
printf 'working\n' > "$repo/input"
printf 'new file\n' > "$repo/new file"
rm "$repo/deleted"
mkdir "$repo/target"
touch "$repo/target/generated" "$repo/output.rpm" "$repo/.DS_Store"
before=$(git -C "$repo" ls-files --stage)
dirty=$(sh "$root/tools/rpm/test-source.sh" "$repo" "$work/dirty.tar")
case "$dirty" in "$clean".worktree.*) ;; *) exit 1 ;; esac
test "$before" = "$(git -C "$repo" ls-files --stage)"
test "$dirty" = "$(sh "$root/tools/rpm/test-source.sh" "$repo" "$work/repeat.tar")"
mkdir "$work/extract"
tar -xf "$work/dirty.tar" -C "$work/extract"
test "$(cat "$work/extract/outpost-0.1.0/input")" = working
test -f "$work/extract/outpost-0.1.0/new file"
for excluded in deleted target output.rpm .DS_Store; do
    test ! -e "$work/extract/outpost-0.1.0/$excluded"
done
printf 'changed again\n' > "$repo/input"
test "$dirty" != "$(sh "$root/tools/rpm/test-source.sh" "$repo" "$work/changed.tar")"
printf '%s\n' 'RPM working-tree snapshot checks passed'
