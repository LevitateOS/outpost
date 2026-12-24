#!/bin/sh
# Snapshot test inputs without changing the user's index or creating a commit.
set -eu
root=$1
archive=$2
work=$(mktemp -d)
trap 'rm -rf "$work"' 0 HUP INT TERM
export GIT_INDEX_FILE="$work/index"
git -C "$root" read-tree HEAD
git -C "$root" add -A -- . ':!.DS_Store' ':!**/.DS_Store'
tree=$(git -C "$root" write-tree)
head=$(git -C "$root" rev-parse --short=12 HEAD)
release="0.1.git$head"
if [ "$tree" != "$(git -C "$root" rev-parse 'HEAD^{tree}')" ]; then
    release="$release.worktree.$(printf '%.12s' "$tree")"
fi
git -C "$root" archive --format=tar --prefix=outpost-0.1.0/ "$tree" > "$archive"
printf '%s\n' "$release"
