#!/bin/sh
set -eu

project_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd -P)
cd "$project_root"

fail() {
    printf 'qemu harness check failed: %s\n' "$1" >&2
    exit 1
}

for script in tools/qemu/qemu-test.sh tools/qemu/provision-base.sh \
    tools/qemu/run-gate2.sh; do
    test -x "$script" || fail "$script is not executable"
    sh -n "$script" || fail "$script has invalid shell syntax"
done

grep -Eq '^qemu-test:' Makefile || fail 'Makefile lacks qemu-test target'
grep -Fq './tools/qemu/qemu-test.sh test' Makefile ||
    fail 'qemu-test does not call the VM harness'
grep -Fq 'qemu-img create -q -f qcow2 -F qcow2 -b "$prepared_image"' \
    tools/qemu/qemu-test.sh || fail 'test disk is not a prepared-base overlay'
grep -Fq 'rsync -a --delete' tools/qemu/qemu-test.sh ||
    fail 'current checkout is not copied into the guest'
if grep -Fq -- '--exclude .git' tools/qemu/qemu-test.sh; then
    fail 'guest copy excludes Git metadata required by the foundation check'
fi
grep -Fq './tests/check-experience.sh' tools/qemu/run-gate2.sh ||
    fail 'guest does not run the Gate 2 checks'
grep -Fq 'rustup component add clippy' tools/qemu/provision-base.sh ||
    fail 'prepared base lacks Clippy required by the Gate 2 checks'
grep -Fq 'AutomaticLoginEnable=True' tools/qemu/provision-base.sh ||
    fail 'guest auto-login is not configured'
grep -Fq 'systemctl set-default multi-user.target' \
    tools/qemu/provision-base.sh ||
    fail 'prepared base would enter the desktop before the Linux build'
grep -Fq 'systemctl start graphical.target' tools/qemu/qemu-test.sh ||
    fail 'test does not enter the desktop after the Linux build'
grep -Fq 'wait_for_desktop' tools/qemu/qemu-test.sh ||
    fail 'test does not verify the auto-login prototype process'
grep -Fq '.cache/outpost-qemu/' .gitignore ||
    fail 'generated QEMU data is not ignored'

printf '%s\n' 'Outpost QEMU harness contract passed'
