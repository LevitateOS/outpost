#!/bin/sh
# Actual GTK input tests on a private loopback Weston display. No running session changes.
# Requires Weston VNC backend, gvnc, python3-gobject-base and a disposable test account.
set -eu
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
exe=${1:?usage: test-overview-ui.sh /absolute/shell-test-executable [capture-directory]}
: "${OUTPOST_TEST_VNC_USER:?set the disposable test account}"
: "${OUTPOST_TEST_VNC_PASSWORD:?set the disposable test password}"
scratch=$(mktemp -d /tmp/outpost-overview-review.XXXXXX)
weston_pid= driver_pid=
cleanup() {
 for pid in "$driver_pid" "$weston_pid"; do
  [ -z "$pid" ] || kill "$pid" 2>/dev/null || :
 done
 [ -z "$driver_pid" ] || wait "$driver_pid" 2>/dev/null || :
 [ -z "$weston_pid" ] || wait "$weston_pid" 2>/dev/null || :
 rm -rf "$scratch"
}
trap cleanup EXIT HUP INT TERM
export XDG_RUNTIME_DIR="$scratch/runtime" XDG_CONFIG_HOME="$scratch/config"
mkdir -p "$XDG_RUNTIME_DIR" "$XDG_CONFIG_HOME"
chmod 700 "$XDG_RUNTIME_DIR"
port=$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1]); s.close()')
printf '[shell]\npanel-position=none\n' > "$scratch/weston.ini"
weston --config="$scratch/weston.ini" --backend=vnc --address=127.0.0.1 --port="$port" --width=1280 --height=800 --disable-transport-layer-security --socket=review --idle-time=0 --log="$scratch/weston.log" >"$scratch/weston-stdout.log" 2>&1 &
weston_pid=$!
for attempt in 1 2 3 4 5; do [ ! -S "$XDG_RUNTIME_DIR/review" ] || break; sleep 1; done
export OUTPOST_TEST_INPUT_SOCKET="$scratch/input"
python3 "$root/tools/overview-input-driver.py" "$port" "$OUTPOST_TEST_INPUT_SOCKET" >"$scratch/input.log" 2>&1 &
driver_pid=$!
for attempt in 1 2 3 4 5; do [ ! -S "$OUTPOST_TEST_INPUT_SOCKET" ] || break; sleep 1; done
if [ ! -S "$OUTPOST_TEST_INPUT_SOCKET" ]; then cat "$scratch/input.log" "$scratch/weston.log"; exit 1; fi
export WAYLAND_DISPLAY=review GDK_BACKEND=wayland GSK_RENDERER=cairo
if [ "$#" -ge 2 ]; then export OUTPOST_UI_REVIEW_DIR="$2"; fi
"$exe" "${OUTPOST_UI_TEST_FILTER:-overview::tests::native_overview_controls}" --ignored --nocapture
