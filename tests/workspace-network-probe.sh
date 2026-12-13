#!/bin/sh
set -eu

preferences=${XDG_CONFIG_HOME:-"$HOME/.config"}/outpost/preferences.conf
runtime=${XDG_RUNTIME_DIR:-"/run/user/$(id -u)"}
state=$runtime/outpost-workspace-policy-v1-1
backup=$(mktemp "$runtime/outpost-network-probe.XXXXXX")
restored=false

wait_for_session() {
    attempt=0
    while [ "$attempt" -lt 50 ]; do
        session_pid=$(systemctl show -p MainPID --value outpost-session.service)
        if systemctl is-active --quiet outpost-session.service &&
            test "$session_pid" -gt 0 && test -e "/proc/$session_pid"; then
            return
        fi
        attempt=$((attempt + 1))
        sleep 0.1
    done
    printf '%s\n' 'Outpost session did not become active' >&2
    return 1
}

wait_for_broker_restart() {
    old_pid=$1
    attempt=0
    while [ "$attempt" -lt 80 ]; do
        new_pid=$(systemctl show -p MainPID --value outpost-network-broker.service)
        if systemctl is-active --quiet outpost-network-broker.service &&
            test "$new_pid" -gt 0 && test "$new_pid" -ne "$old_pid"; then
            return
        fi
        attempt=$((attempt + 1))
        sleep 0.1
    done
    printf '%s\n' 'Outpost network broker did not restart' >&2
    return 1
}

wait_for_workspace_stop() {
    supervisor=$1
    attempt=0
    while [ "$attempt" -lt 80 ]; do
        if test -f "$state" && grep -qx 'state=stopped' "$state" &&
            ! test -e "/proc/$supervisor"; then
            return
        fi
        attempt=$((attempt + 1))
        sleep 0.1
    done
    printf '%s\n' 'Workspace did not fail closed after broker loss' >&2
    return 1
}

restore_workspace() {
    if [ "$restored" = false ]; then
        sudo systemctl stop outpost-session.service
        cp "$backup" "$preferences"
        sudo systemctl reset-failed outpost-session.service
        sudo systemctl start outpost-session.service
        wait_for_session
        restored=true
    fi
}

cleanup() {
    status=$?
    trap - 0 1 2 15
    restore_workspace || status=$?
    rm -f "$backup"
    exit "$status"
}
trap cleanup 0 1 2 15

test -f "$preferences"
cp "$preferences" "$backup"
test -S /run/outpost/network-broker-v1.sock
systemctl is-active --quiet outpost-network-broker.service

python3 - <<'PY'
import socket
import time

for attempt in range(50):
    stream = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    try:
        stream.connect("/run/outpost/network-broker-v1.sock")
        break
    except ConnectionRefusedError:
        stream.close()
        time.sleep(0.1)
else:
    raise AssertionError("network broker did not accept connections")
stream.sendall(b"v1 authorize 4095\n")
try:
    response = stream.recv(32)
except ConnectionError:
    response = b""
assert response != b"authorized\n", response
PY

sudo systemctl stop outpost-session.service
sed -i \
    -e 's/workspace\.1\.profile=.*/workspace.1.profile=sandboxed/' \
    -e 's/workspace\.1\.root=.*/workspace.1.root=blocked/' \
    -e 's/workspace\.1\.network=.*/workspace.1.network=enabled/' \
    "$preferences"
sudo systemctl reset-failed outpost-session.service
sudo systemctl start outpost-session.service
wait_for_session

attempt=0
while [ "$attempt" -lt 50 ]; do
    if test -f "$state" && grep -qx 'profile=sandboxed' "$state"; then
        break
    fi
    attempt=$((attempt + 1))
    sleep 0.1
done
grep -qx 'state=running' "$state"
grep -qx 'profile=sandboxed' "$state"
grep -qx 'root=blocked' "$state"
grep -qx 'network=enabled' "$state"
test "$(systemctl show -p NRestarts --value outpost-session.service)" -eq 0

supervisor=$(sed -n 's/^supervisor-pid=//p' "$state")
test -n "$supervisor"
sudo ip -brief link show op0001h >/dev/null
sudo nsenter -t "$supervisor" -n ip route | grep -q '^default via 10\.200\.1\.1 dev eth0'
sudo nsenter -t "$supervisor" -n ping -c 1 -W 2 1.1.1.1 >/dev/null
sudo nsenter -t "$supervisor" -n getent ahostsv4 example.com >/dev/null
sudo nsenter -t "$supervisor" -n curl -fsS --connect-timeout 5 \
    https://example.com/ >/dev/null

if sudo nsenter -t "$supervisor" -n ping -c 1 -W 1 10.200.1.1 >/dev/null 2>&1; then
    printf '%s\n' 'Sandboxed Workspace reached its host gateway' >&2
    exit 1
fi
host_gateway=$(ip route show default | awk 'NR == 1 { print $3 }')
test -n "$host_gateway"
if sudo nsenter -t "$supervisor" -n ping -c 1 -W 1 "$host_gateway" >/dev/null 2>&1; then
    printf '%s\n' 'Sandboxed Workspace reached the host LAN gateway' >&2
    exit 1
fi
test -z "$(sudo nsenter -t "$supervisor" -n ip -6 route show default)"
if sudo nsenter -t "$supervisor" -n ping -6 -c 1 -W 1 2001:4860:4860::8888 \
    >/dev/null 2>&1; then
    printf '%s\n' 'Sandboxed Workspace reached external IPv6' >&2
    exit 1
fi

rules=$(sudo nft list table ip outpost_w0001)
printf '%s\n' "$rules" | grep -Fq 'iifname "op0001h" drop'
resolver=$(awk '$1 == "nameserver" && $2 ~ /^[0-9.]+$/ { print $2; exit }' /etc/resolv.conf)
test -n "$resolver"
printf '%s\n' "$rules" | grep -Fq "ip daddr $resolver udp dport 53 accept"
printf '%s\n' "$rules" | grep -Fq "ip daddr $resolver tcp dport 53 accept"
printf '%s\n' "$rules" | grep -Fq 'ip daddr 10.0.0.0/8 drop'
printf '%s\n' "$rules" | grep -Fq 'masquerade'

broker=$(systemctl show -p MainPID --value outpost-network-broker.service)
test "$broker" -gt 0
sudo systemctl kill -s KILL outpost-network-broker.service
wait_for_broker_restart "$broker"
wait_for_workspace_stop "$supervisor"
systemctl is-active --quiet outpost-session.service
test "$(systemctl show -p NRestarts --value outpost-session.service)" -eq 0
if sudo ip link show op0001h >/dev/null 2>&1; then
    printf '%s\n' 'Workspace veth survived broker recovery' >&2
    exit 1
fi
if sudo nft list table ip outpost_w0001 >/dev/null 2>&1; then
    printf '%s\n' 'Workspace nft table survived broker recovery' >&2
    exit 1
fi
if sudo test -e /run/netns/outpost-w0001; then
    printf '%s\n' 'Workspace network namespace survived broker recovery' >&2
    exit 1
fi

sudo systemctl stop outpost-session.service
sed -i \
    -e 's/workspace\.1\.profile=.*/workspace.1.profile=host-access/' \
    -e 's/workspace\.1\.root=.*/workspace.1.root=allowed/' \
    -e 's/workspace\.1\.network=.*/workspace.1.network=disabled/' \
    "$preferences"
sudo systemctl reset-failed outpost-session.service
sudo systemctl start outpost-session.service
wait_for_session

attempt=0
while [ "$attempt" -lt 50 ]; do
    if test -f "$state" && grep -qx 'state=running' "$state" &&
        grep -qx 'profile=host-access' "$state" &&
        grep -qx 'root=allowed' "$state" &&
        grep -qx 'network=disabled' "$state"; then
        break
    fi
    attempt=$((attempt + 1))
    sleep 0.1
done
grep -qx 'state=running' "$state"
supervisor=$(sed -n 's/^supervisor-pid=//p' "$state")
host_process=$$
test -n "$supervisor"
for namespace in net user; do
    test "$(readlink "/proc/$supervisor/ns/$namespace")" != \
        "$(readlink "/proc/$host_process/ns/$namespace")"
done
for namespace in pid mnt; do
    test "$(readlink "/proc/$supervisor/ns/$namespace")" = \
        "$(readlink "/proc/$host_process/ns/$namespace")"
done
grep -q '^NoNewPrivs:[[:space:]]*0$' "/proc/$supervisor/status"
test "$(awk 'NR == 1 { print $1 ":" $2 ":" $3 }' "/proc/$supervisor/uid_map")" = '0:1000:1'
test "$(sudo nsenter -t "$supervisor" -U -n --setuid 0 id -u)" = 0
test "$(sudo nsenter -t "$supervisor" -n ip -brief link show | awk '$1 != "lo" { count++ } END { print count + 0 }')" -eq 0
sudo nsenter -t "$supervisor" -n ip link show lo | grep -q 'state UNKNOWN'
test -z "$(sudo nsenter -t "$supervisor" -n ip route show)"
test -z "$(sudo nsenter -t "$supervisor" -n ip -6 route show default)"
sudo nsenter -t "$supervisor" -n ping -c 1 -W 1 127.0.0.1 >/dev/null
sudo nsenter -t "$supervisor" -n ping -6 -c 1 -W 1 ::1 >/dev/null
sudo nsenter -t "$supervisor" -U -n --setuid 0 test ! -r /root
if sudo nsenter -t "$supervisor" -U -n --setuid 0 nsenter -t 1 -n true \
    >/dev/null 2>&1; then
    printf '%s\n' 'Namespace root entered the host network namespace' >&2
    exit 1
fi

restore_workspace
if sudo ip link show op0001h >/dev/null 2>&1; then
    printf '%s\n' 'Workspace veth survived lease teardown' >&2
    exit 1
fi
if sudo nft list table ip outpost_w0001 >/dev/null 2>&1; then
    printf '%s\n' 'Workspace nft table survived lease teardown' >&2
    exit 1
fi

rm -f "$backup"
trap - 0 1 2 15
printf '%s\n' 'Outpost Workspace network probe passed'
