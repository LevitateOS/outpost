#!/bin/sh
# Snapshot test inputs without changing the user's index or creating a commit.
set -eu
root=$1
archive=$2
work=$(mktemp -d)
trap 'rm -rf "$work"' 0 HUP INT TERM
export GIT_INDEX_FILE="$work/index"
git -C "$root" read-tree HEAD
# Let Git honor ignore rules during discovery. Negative pathspecs for an
# already ignored .DS_Store can make git add fail on macOS.
git -C "$root" add -A -- .
# Strip Finder metadata from the temporary index even if it is not ignored.
git -C "$root" rm -q --cached --ignore-unmatch -- .DS_Store ':(glob)**/.DS_Store'
tree=$(git -C "$root" write-tree)
head=$(git -C "$root" rev-parse --short=12 HEAD)
release="0.1.git$head"
if [ "$tree" != "$(git -C "$root" rev-parse 'HEAD^{tree}')" ]; then
    release="$release.worktree.$(printf '%.12s' "$tree")"
fi
git -C "$root" archive --format=tar --prefix=outpost-0.1.0/ "$tree" > "$archive"
printf '%s\n' "$release"
