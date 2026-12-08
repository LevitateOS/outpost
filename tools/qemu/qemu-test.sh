#!/bin/sh
set -eu

project_root=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd -P)
cache_dir=${OUTPOST_QEMU_CACHE_DIR:-"$project_root/.cache/outpost-qemu"}
rocky_release=10.3
rocky_build=10.3-20261112.0
rocky_image="Rocky-10-GenericCloud-Base-${rocky_build}.aarch64.qcow2"
rocky_url="https://download.rockylinux.org/pub/rocky/${rocky_release}/images/aarch64"
cloud_image="$cache_dir/$rocky_image"
checksum_file="$cache_dir/$rocky_image.CHECKSUM"
prepared_image="$cache_dir/outpost-rocky-${rocky_build}-prepared.qcow2"
prepared_stamp="$cache_dir/outpost-rocky-${rocky_build}-prepared.sha256"
ssh_key="$cache_dir/outpost-qemu-ed25519"
ssh_port=${OUTPOST_QEMU_SSH_PORT:-2222}
guest_cpus=${OUTPOST_QEMU_CPUS:-4}
guest_memory=${OUTPOST_QEMU_MEMORY:-8192}
guest_disk_size=${OUTPOST_QEMU_DISK_SIZE:-40G}
qemu_pid=
run_dir=
test_passed=false

say() {
    printf 'outpost-qemu: %s\n' "$*"
}

fail() {
    printf 'outpost-qemu: %s\n' "$*" >&2
    exit 1
}

require_command() {
    command -v "$1" >/dev/null 2>&1 ||
        fail "missing host command '$1' (see tools/qemu/README.md)"
}

sha256_file() {
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | awk '{ print $1 }'
    else
        shasum -a 256 "$1" | awk '{ print $1 }'
    fi
}

find_firmware() {
    if [ -n "${OUTPOST_QEMU_FIRMWARE:-}" ]; then
        test -f "$OUTPOST_QEMU_FIRMWARE" ||
            fail "OUTPOST_QEMU_FIRMWARE is not a file: $OUTPOST_QEMU_FIRMWARE"
        printf '%s\n' "$OUTPOST_QEMU_FIRMWARE"
        return
    fi

    qemu_binary=$(command -v qemu-system-aarch64)
    qemu_prefix=$(CDPATH= cd -- "$(dirname -- "$qemu_binary")/.." && pwd -P)
    for candidate in \
        "$qemu_prefix/share/qemu/edk2-aarch64-code.fd" \
        /usr/share/AAVMF/AAVMF_CODE.fd \
        /usr/share/edk2/aarch64/QEMU_EFI.fd \
        /usr/share/qemu-efi-aarch64/QEMU_EFI.fd; do
        if [ -f "$candidate" ]; then
            printf '%s\n' "$candidate"
            return
        fi
    done
    fail 'AArch64 UEFI firmware not found; set OUTPOST_QEMU_FIRMWARE'
}

select_acceleration() {
    if [ -n "${OUTPOST_QEMU_ACCEL:-}" ]; then
        printf '%s\n' "$OUTPOST_QEMU_ACCEL"
        return
    fi
    case "$(uname -s)" in
        Darwin) printf '%s\n' hvf ;;
        Linux)
            if [ -r /dev/kvm ] && [ -w /dev/kvm ]; then
                printf '%s\n' kvm
            else
                printf '%s\n' tcg
            fi
            ;;
        *) printf '%s\n' tcg ;;
    esac
}

select_cpu() {
    case "$1" in
        hvf|kvm) printf '%s\n' host ;;
        *) printf '%s\n' max ;;
    esac
}

select_display() {
    if [ -n "${OUTPOST_QEMU_DISPLAY:-}" ]; then
        printf '%s\n' "$OUTPOST_QEMU_DISPLAY"
        return
    fi
    case "$(uname -s)" in
        Darwin) printf '%s\n' cocoa ;;
        *) printf '%s\n' gtk ;;
    esac
}

check_host() {
    require_command qemu-system-aarch64
    require_command qemu-img
    require_command curl
    require_command ssh
    require_command ssh-keygen
    require_command rsync
    require_command awk
    if ! command -v sha256sum >/dev/null 2>&1; then
        require_command shasum
    fi
    if ! command -v hdiutil >/dev/null 2>&1 &&
       ! command -v xorriso >/dev/null 2>&1 &&
       ! command -v genisoimage >/dev/null 2>&1 &&
       ! command -v mkisofs >/dev/null 2>&1; then
        fail 'need hdiutil, xorriso, genisoimage, or mkisofs to create cloud-init media'
    fi

    host_arch=$(uname -m)
    case "$host_arch" in
        arm64|aarch64) ;;
        *) fail "this target requires an ARM64 host; found $host_arch" ;;
    esac

    firmware=$(find_firmware)
    acceleration=$(select_acceleration)
    display=$(select_display)
    say "host ready: firmware=$firmware acceleration=$acceleration display=$display"
}

create_seed() {
    seed_dir=$1
    seed_image=$2
    if command -v hdiutil >/dev/null 2>&1; then
        hdiutil makehybrid -quiet -iso -joliet \
            -default-volume-name CIDATA -o "$seed_image" "$seed_dir"
    elif command -v xorriso >/dev/null 2>&1; then
        xorriso -as mkisofs -quiet -V CIDATA -J -R \
            -o "$seed_image" "$seed_dir"
    elif command -v genisoimage >/dev/null 2>&1; then
        genisoimage -quiet -V CIDATA -J -R -o "$seed_image" "$seed_dir"
    else
        mkisofs -quiet -V CIDATA -J -R -o "$seed_image" "$seed_dir"
    fi
}

make_cloud_init() {
    instance_id=$1
    seed_dir=$2
    seed_image=$3
    public_key=$(sed -n '1p' "$ssh_key.pub")
    mkdir -p "$seed_dir"
    cat >"$seed_dir/meta-data" <<EOF
instance-id: $instance_id
local-hostname: outpost-qemu
EOF
    cat >"$seed_dir/user-data" <<EOF
#cloud-config
users:
  - default
  - name: outpost
    gecos: Outpost Test User
    groups: [wheel]
    sudo: ALL=(ALL) NOPASSWD:ALL
    shell: /bin/bash
    lock_passwd: false
    ssh_authorized_keys:
      - $public_key
ssh_pwauth: false
disable_root: true
growpart:
  mode: auto
  devices: ['/']
resize_rootfs: true
EOF
    create_seed "$seed_dir" "$seed_image"
}

download_cloud_image() {
    mkdir -p "$cache_dir"
    if [ ! -f "$checksum_file" ]; then
        say "downloading Rocky checksum"
        curl --fail --location --retry 3 \
            --output "$checksum_file.part" "$rocky_url/$rocky_image.CHECKSUM"
        mv "$checksum_file.part" "$checksum_file"
    fi
    expected_checksum=$(awk '
        {
            for (field = 1; field <= NF; field++) {
                value = $field
                gsub(/[^[:xdigit:]]/, "", value)
                if (length(value) == 64) {
                    print value
                    exit
                }
            }
        }
    ' "$checksum_file")
    test -n "$expected_checksum" ||
        fail "could not parse SHA-256 from $checksum_file"

    if [ ! -f "$cloud_image" ]; then
        say "downloading $rocky_image"
        curl --fail --location --retry 3 --continue-at - \
            --output "$cloud_image.part" "$rocky_url/$rocky_image"
        mv "$cloud_image.part" "$cloud_image"
    fi
    actual_checksum=$(sha256_file "$cloud_image")
    test "$actual_checksum" = "$expected_checksum" ||
        fail "Rocky image checksum mismatch (remove $cloud_image and retry)"
    rocky_checksum=$actual_checksum
}

ensure_ssh_key() {
    if [ ! -f "$ssh_key" ]; then
        say 'creating a local VM-only SSH key'
        ssh-keygen -q -t ed25519 -N '' -C outpost-qemu -f "$ssh_key"
    fi
    test -f "$ssh_key.pub" || fail "missing public key $ssh_key.pub"
}

ssh_guest() {
    ssh -i "$ssh_key" -p "$ssh_port" \
        -o BatchMode=yes \
        -o ConnectTimeout=5 \
        -o StrictHostKeyChecking=no \
        -o UserKnownHostsFile=/dev/null \
        -o LogLevel=ERROR \
        outpost@127.0.0.1 "$@"
}

start_qemu() {
    mode=$1
    disk_image=$2
    seed_image=$3
    serial_log=$4
    firmware=$(find_firmware)
    acceleration=$(select_acceleration)
    cpu=$(select_cpu "$acceleration")

    if [ "$mode" = gui ]; then
        display=$(select_display)
        qemu-system-aarch64 \
            -name 'Outpost Gate 3' \
            -machine "virt,accel=$acceleration,gic-version=3" \
            -cpu "$cpu" -smp "$guest_cpus" -m "$guest_memory" \
            -bios "$firmware" \
            -drive "if=none,id=osdisk,file=$disk_image,format=qcow2,discard=unmap" \
            -device virtio-blk-pci,drive=osdisk,bootindex=0 \
            -drive "if=none,id=seed,file=$seed_image,format=raw,readonly=on" \
            -device virtio-blk-pci,drive=seed \
            -device virtio-net-pci,netdev=net0 \
            -netdev "user,id=net0,hostfwd=tcp:127.0.0.1:$ssh_port-:22" \
            -device virtio-rng-pci \
            -device virtio-gpu-pci \
            -device qemu-xhci \
            -device usb-kbd \
            -device usb-tablet \
            -display "$display" \
            -serial "file:$serial_log" \
            -monitor none -no-reboot >"$run_dir/qemu.log" 2>&1 &
    else
        qemu-system-aarch64 \
            -name 'Outpost Rocky base preparation' \
            -machine "virt,accel=$acceleration,gic-version=3" \
            -cpu "$cpu" -smp "$guest_cpus" -m "$guest_memory" \
            -bios "$firmware" \
            -drive "if=none,id=osdisk,file=$disk_image,format=qcow2,discard=unmap" \
            -device virtio-blk-pci,drive=osdisk,bootindex=0 \
            -drive "if=none,id=seed,file=$seed_image,format=raw,readonly=on" \
            -device virtio-blk-pci,drive=seed \
            -device virtio-net-pci,netdev=net0 \
            -netdev "user,id=net0,hostfwd=tcp:127.0.0.1:$ssh_port-:22" \
            -device virtio-rng-pci \
            -display none \
            -serial "file:$serial_log" \
            -monitor none -no-reboot >"$run_dir/qemu.log" 2>&1 &
    fi
    qemu_pid=$!
}

wait_for_ssh() {
    attempts=180
    while [ "$attempts" -gt 0 ]; do
        if ssh_guest true >/dev/null 2>&1; then
            return
        fi
        if ! kill -0 "$qemu_pid" 2>/dev/null; then
            tail -n 80 "$run_dir/qemu.log" "$run_dir/serial.log" >&2 || true
            fail 'QEMU exited before SSH became ready'
        fi
        attempts=$((attempts - 1))
        sleep 5
    done
    tail -n 80 "$run_dir/serial.log" >&2 || true
    fail 'timed out waiting for Rocky Linux SSH'
}

wait_for_qemu_exit() {
    attempts=120
    while kill -0 "$qemu_pid" 2>/dev/null && [ "$attempts" -gt 0 ]; do
        attempts=$((attempts - 1))
        sleep 1
    done
    if kill -0 "$qemu_pid" 2>/dev/null; then
        fail 'guest did not power off within two minutes'
    fi
    wait "$qemu_pid"
    qemu_pid=
}

wait_for_outpost() {
    attempts=60
    while [ "$attempts" -gt 0 ]; do
        if ssh_guest "systemctl is-active --quiet outpost-session.service && find /run/user/1000 -maxdepth 1 -type s -name 'wayland-*' | grep -q . && pgrep -x ptyxis >/dev/null && pgrep -x firefox >/dev/null && test -f /run/user/1000/outpost-overview-ready && grep -qx '2 live Workspace framebuffers' /run/user/1000/outpost-overview-ready"; then
            return
        fi
        if ! kill -0 "$qemu_pid" 2>/dev/null; then
            tail -n 80 "$run_dir/qemu.log" "$run_dir/serial.log" >&2 || true
            fail 'QEMU exited before the direct Outpost session became ready'
        fi
        attempts=$((attempts - 1))
        sleep 2
    done
    ssh_guest 'sudo journalctl -u outpost-session.service -b --no-pager' >&2 || true
    fail 'direct Outpost session did not acquire the QEMU display'
}

verify_live_metrics() {
    first_metrics="$run_dir/metrics-first"
    second_metrics="$run_dir/metrics-second"
    ssh_guest 'cat /run/user/1000/outpost-gate3-metrics' >"$first_metrics"
    sleep 2
    ssh_guest 'cat /run/user/1000/outpost-gate3-metrics' >"$second_metrics"
    for metric in surface_commits workspace_1_commits workspace_2_commits \
        output_frames workspace_1_frames workspace_2_frames frame_callbacks; do
        first_value=$(sed -n "s/^$metric=//p" "$first_metrics")
        second_value=$(sed -n "s/^$metric=//p" "$second_metrics")
        test -n "$first_value" && test -n "$second_value" ||
            fail "Gate 3 metrics omitted $metric"
        test "$second_value" -gt "$first_value" ||
            fail "$metric did not advance while both Workspace clients changed"
        say "$metric advanced from $first_value to $second_value"
    done
}

prepare_base() {
    provision_hash=$(sha256_file "$project_root/tools/qemu/provision-base.sh")
    printf '%s\n%s\n%s\n' "$rocky_checksum" "$provision_hash" "$guest_disk_size" \
        >"$run_dir/base-inputs"
    base_fingerprint=$(sha256_file "$run_dir/base-inputs")
    if [ -f "$prepared_image" ] && [ -f "$prepared_stamp" ] &&
       [ "$(sed -n '1p' "$prepared_stamp")" = "$base_fingerprint" ]; then
        say 'reusing prepared Rocky desktop base'
        return
    fi

    say 'preparing Rocky Outpost base (first run installs the exact test dependencies)'
    base_build="$run_dir/prepared.qcow2"
    qemu-img create -q -f qcow2 -F qcow2 -b "$cloud_image" "$base_build"
    qemu-img resize -q "$base_build" "$guest_disk_size"
    make_cloud_init "outpost-base-$base_fingerprint" \
        "$run_dir/base-seed" "$run_dir/base-seed.iso"
    start_qemu headless "$base_build" "$run_dir/base-seed.iso" \
        "$run_dir/serial.log"
    wait_for_ssh
    say 'installing the Rocky Outpost test dependencies and Rust'
    ssh_guest 'sudo sh -s' <"$project_root/tools/qemu/provision-base.sh"
    ssh_guest 'sudo poweroff' >/dev/null 2>&1 || true
    wait_for_qemu_exit
    mv "$base_build" "$prepared_image"
    printf '%s\n' "$base_fingerprint" >"$prepared_stamp"
    say 'prepared Rocky desktop base cached'
}

copy_and_build() {
    say 'copying the current checkout into the ephemeral guest'
    ssh_transport="ssh -i $ssh_key -p $ssh_port -o BatchMode=yes -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o LogLevel=ERROR"
    rsync -a --delete \
        --exclude .cache \
        --exclude target \
        --exclude '*/target' \
        -e "$ssh_transport" \
        "$project_root/" outpost@127.0.0.1:/home/outpost/src/

    say 'building and checking Gate 3 inside Rocky Linux'
    ssh_guest 'sh -s' <"$project_root/tools/qemu/run-gate3.sh"
}

cleanup() {
    if [ -n "$qemu_pid" ] && kill -0 "$qemu_pid" 2>/dev/null; then
        kill "$qemu_pid" 2>/dev/null || true
        wait "$qemu_pid" 2>/dev/null || true
        qemu_pid=
    fi
    if [ -n "$run_dir" ] && [ -d "$run_dir" ]; then
        case "$run_dir" in
            "${TMPDIR:-/tmp}"/outpost-qemu.*) rm -rf -- "$run_dir" ;;
            *) printf 'outpost-qemu: refusing to remove unexpected path %s\n' "$run_dir" >&2 ;;
        esac
    fi
}

handle_interrupt() {
    if [ "$test_passed" = true ]; then
        exit 0
    fi
    exit 1
}

run_test() {
    check_host
    mkdir -p "$cache_dir"
    run_dir=$(mktemp -d "${TMPDIR:-/tmp}/outpost-qemu.XXXXXX") ||
        fail 'could not create temporary VM directory'
    trap cleanup 0
    trap handle_interrupt HUP INT TERM
    ensure_ssh_key
    download_cloud_image
    prepare_base

    say 'creating a fresh ephemeral test overlay'
    qemu-img create -q -f qcow2 -F qcow2 -b "$prepared_image" \
        "$run_dir/test.qcow2"
    qemu-img resize -q "$run_dir/test.qcow2" "$guest_disk_size"
    make_cloud_init "outpost-test-$(date +%s)" \
        "$run_dir/test-seed" "$run_dir/test-seed.iso"
    start_qemu gui "$run_dir/test.qcow2" "$run_dir/test-seed.iso" \
        "$run_dir/serial.log"
    wait_for_ssh
    copy_and_build

    say 'Gate 3 checks passed in Rocky Linux; starting Outpost directly'
    ssh_guest 'sudo systemctl start graphical.target'
    wait_for_outpost
    verify_live_metrics
    test_passed=true
    say 'direct Outpost Overview is rendering changing Ptyxis and Firefox clients without GNOME/Mutter'
    say 'press F1 for Overview, F2 for Workspace 1, or F3 for Workspace 2'
    say 'close the QEMU window or press Ctrl-C to discard the VM'
    wait "$qemu_pid"
    qemu_pid=
}

case "${1:-test}" in
    check) check_host ;;
    test) run_test ;;
    *) fail "usage: $0 [check|test]" ;;
esac
