#!/bin/sh
set -eu
root=$(git rev-parse --show-toplevel)
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
git archive 824bd13:applications/pinball | tar -x -C "$scratch"
cat "$(dirname "$0")/survey.rs" >> "$scratch/src/tests.rs"
cd "$scratch"
if [ "${1:-}" != "" ]; then
    sed 's/(374., 0., 142.)/(374., 32., 128.)/;s/(346., 0., 96.)/(346., 14., 96.)/' data/frontier.rs > candidate
    mv candidate data/frontier.rs
fi
test_name=frontier_survey
if [ "${1:-}" = upper ] || [ "${1:-}" = combined ]; then
    if [ "$1" = upper ]; then test_name=cross_feed; fi
    export HOOD=1
    sed 's/(380., 282.)/(392., 247.)/;s/(312., 403.)/(282., 403.)/;s/(294., 159.)/(368., 258.)/;s/(187., 525.)/(0., 525.)/;s/(351., 342.), (370., 365.), (389., 388.)/(-100., 440.), (-150., 440.), (-200., 440.)/' data/frontier.rs > candidate
    mv candidate data/frontier.rs
    sed "s/blade(i, REST)/blade(i, if i==2 {1.571} else {REST})/;s/min(REST)/min(if i==2 {1.571} else {REST})/;s/max(RAISED)/max(if i==2 {0.56} else {RAISED})/" src/lib.rs > candidate
    mv candidate src/lib.rs
fi
CARGO_TARGET_DIR="$root/applications/pinball/target" cargo test --locked --release --lib "$test_name" -- --nocapture
