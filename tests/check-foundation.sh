#!/bin/sh
set -eu

project_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)
cd "$project_root"

fail() {
    printf 'foundation check failed: %s\n' "$1" >&2
    exit 1
}

repository_root=$(git rev-parse --show-toplevel 2>/dev/null) ||
    fail 'project is not inside a Git repository'
test "$repository_root" = "$project_root" ||
    fail 'Outpost project root is not its Git repository root'

for required in \
    README.md AGENTS.md \
    hdae/PROJECT.md hdae/ARCHITECTURE.md hdae/PLAN.md hdae/STATUS.md \
    hdae/LEGACY-GATE-MAP.md \
    docs/ENGINEERING-CONTRACT.md docs/DESIGN-SYSTEM.md \
    design/README.md .hdae/manifest .hdae/VERSION; do
    test -s "$required" || fail "missing or empty $required"
done

test -L .agents/skills/hdae-development || fail 'missing Agent skill link'
test -L .claude/skills/hdae-development || fail 'missing Claude skill link'
test -s .agents/skills/hdae-development/SKILL.md || fail 'broken Agent skill link'
test -s .claude/skills/hdae-development/SKILL.md || fail 'broken Claude skill link'

agent_skill=$(CDPATH= cd -- .agents/skills/hdae-development && pwd -P)
claude_skill=$(CDPATH= cd -- .claude/skills/hdae-development && pwd -P)
test "$agent_skill" = "$claude_skill" || fail 'skill links resolve differently'

gate_count=$(find hdae/gates-* -mindepth 1 -maxdepth 1 -type d | wc -l | tr -d ' ')
test "$gate_count" -ge 13 || fail "expected the 12 foundation gates and approved follow-ons, found $gate_count"

for expected_gate in \
    1-clean-project-foundation \
    2-experience-design-system \
    3-architecture-performance-feasibility \
    4-core-desktop-runtime \
    5-workflows-application-platform \
    5.1-native-editor \
    6-isolation-agents-policy \
    7-system-care-experience \
    7.1-privileged-transaction-broker \
    7.2-update-rollback \
    7.3-safe-mode-diagnostics-recovery \
    7.4-reproducible-distribution \
    8-integrated-alpha-hardware; do
    find hdae/gates-* -mindepth 1 -maxdepth 1 -type d \
        -name "$expected_gate" | grep -q . || fail "missing gate $expected_gate"
done

for gate in hdae/gates-*/*/GATE.md; do
    test -s "$gate" || fail "missing gate manifest: $gate"
    for heading in \
        '## Source' '## Goal' '## Approved scope' '## Non-goals' \
        '## Completed work' '## Remaining work' '## Acceptance criteria' \
        '## Verification plan' '## Evidence' '## Decisions and limitations' \
        '## Delivery strategy' '## Review policy and outcome'; do
        grep -Fqx "$heading" "$gate" || fail "$gate lacks $heading"
    done
done

legacy_rows=$(grep -Ec '^\| [0-9]' hdae/LEGACY-GATE-MAP.md)
test "$legacy_rows" = 35 || fail "expected 35 legacy mappings, found $legacy_rows"

grep -Fq '# Outpost' README.md || fail 'README lacks Outpost product name'
grep -Fq '**Overview** is the always-live view of every Workspace.' hdae/PROJECT.md ||
    fail 'project lacks Overview terminology'
if grep -Rnw --include='*.md' . -e 'Summary' >/dev/null; then
    fail 'current documentation still uses Summary'
fi

grep -Fq 'Overview is always live while visible' hdae/ARCHITECTURE.md ||
    fail 'architecture lacks always-live Overview invariant'
grep -Fq 'one containerized isolation domain' hdae/ARCHITECTURE.md ||
    fail 'architecture lacks one Workspace container invariant'
grep -Fq 'Smithay supplies pristine-upstream' hdae/ARCHITECTURE.md ||
    fail 'architecture lacks confirmed pristine Smithay stack'
grep -Fq 'Rocky Linux 10 AArch64/ARM64' hdae/PROJECT.md ||
    fail 'project lacks ARM64 Rocky QEMU baseline'

mockup_count=$(find design/mockups -maxdepth 1 -type f -name '*.png' | wc -l | tr -d ' ')
background_count=$(find design/backgrounds -maxdepth 1 -type f -name '*.png' | wc -l | tr -d ' ')
test "$mockup_count" = 7 || fail "expected 7 basic mockups, found $mockup_count"
test "$background_count" = 10 || fail "expected 10 backgrounds, found $background_count"

if find design/mockups -type f | grep -Ei '/[^/]*(settings|dialog|modal|launcher|applications-window|files-window|search-window)[^/]*$' >/dev/null; then
    fail 'excluded Settings/dialog/launcher mockup found in retained foundation assets'
fi

if test -d hdae/gates-todo/1-clean-project-foundation && \
    find . -path './.hdae' -prune -o -type f \
        \( -name '*.rs' -o -name '*.c' -o -name '*.cc' -o -name '*.cpp' \
           -o -name '*.h' -o -name '*.vala' -o -name '*.go' \) -print | grep . >/dev/null; then
    fail 'product source exists while the clean-foundation gate is open'
fi

if find . -type f \( -name '*.patch' -o -name '*.diff' \) -print | grep . >/dev/null; then
    fail 'upstream patch artifact exists in the clean foundation'
fi

printf 'Outpost foundation passed\n'
