#!/bin/sh
set -eu

repo=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
launcher=$repo/crates/outpost-workspace/target/release/outpost-workspace-launcher
supervisor=$repo/crates/outpost-workspace/target/release/outpost-workspace-supervisor

test -x "$launcher"
test -x "$supervisor"

REPO=$repo python3 - <<'PY'
import os
import pathlib
import shutil
import socket
import subprocess
import tempfile
import time

repo = pathlib.Path(os.environ["REPO"])
launcher = repo / "crates/outpost-workspace/target/release/outpost-workspace-launcher"
binary_dir = str(launcher.parent)
root = pathlib.Path(tempfile.mkdtemp(prefix="outpost-share-probe.", dir="/home/outpost"))


def policy(*shares):
    lines = [
        "version=2",
        "workspace=9",
        "profile=sandboxed",
        "root=blocked",
        "network=disabled",
    ]
    for identifier, access, path, destination in shares:
        lines.append(
            f"share={identifier}:{access}:{os.fsencode(path).hex()}:{os.fsencode(destination).hex()}"
        )
    return "\n".join(lines) + "\n"


def start(contents):
    control_parent, control_child = socket.socketpair()
    ready_parent, ready_child = socket.socketpair()
    environment = os.environ.copy()
    environment.update(
        OUTPOST_WORKSPACE_CONTROL_FD=str(control_child.fileno()),
        OUTPOST_WORKSPACE_READY_FD=str(ready_child.fileno()),
        OUTPOST_WORKSPACE_POLICY=contents,
        PATH=binary_dir + os.pathsep + environment["PATH"],
    )
    process = subprocess.Popen(
        [str(launcher)],
        env=environment,
        pass_fds=(control_child.fileno(), ready_child.fileno()),
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
        text=True,
    )
    control_child.close()
    ready_child.close()
    ready_parent.settimeout(5)
    return process, control_parent, ready_parent


def namespace_child(process):
    children = pathlib.Path(f"/proc/{process.pid}/task/{process.pid}/children")
    for _ in range(50):
        values = children.read_text().split()
        if values:
            return int(values[0])
        time.sleep(0.1)
    raise AssertionError("Workspace namespace child was not published")


def nsenter(pid, script, check=True):
    return subprocess.run(
        ["sudo", "nsenter", "-t", str(pid), "-m", "-p", "--", "sh", "-eu", "-c", script],
        check=check,
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
    )


try:
    assert not pathlib.Path("/tmp2").exists(), "host unexpectedly has /tmp2 before probe"
    read_only = root / "read-only"
    read_write = root / "read-write"
    tmp_source = pathlib.Path(tempfile.mkdtemp(prefix="outpost-tmp-share.", dir="/tmp"))
    read_only.mkdir()
    read_write.mkdir()
    (read_only / "source.txt").write_text("read-only source\n")
    (read_write / "source.txt").write_text("read-write source\n")
    (tmp_source / "source.txt").write_text("tmp-backed source\n")

    process, control, ready = start(
        policy(
            (1, "read-only", read_only, "/tmp2"),
            (2, "read-write", read_write, "/tmp"),
        )
    )
    response = ready.recv(32)
    if response != b"ready\n":
        process.wait(timeout=5)
        raise AssertionError(process.stderr.read())
    child = namespace_child(process)

    mounted_ro = nsenter(child, "findmnt -n -o VFS-OPTIONS -T /tmp2", check=False)
    mounted_rw = nsenter(child, "findmnt -n -o VFS-OPTIONS -T /tmp", check=False)
    if mounted_ro.returncode or mounted_rw.returncode:
        mounts = nsenter(child, "cat /proc/self/mountinfo", check=False).stdout
        raise AssertionError(
            f"RO: {mounted_ro.stderr}; RW: {mounted_rw.stderr}; mounts:\n{mounts}"
        )
    options_ro = mounted_ro.stdout.strip()
    options_rw = mounted_rw.stdout.strip()
    for required in ("ro", "nosuid", "nodev", "noexec"):
        assert required in options_ro.split(","), (required, options_ro)
    for required in ("rw", "nosuid", "nodev"):
        assert required in options_rw.split(","), (required, options_rw)

    denied = nsenter(child, "touch /tmp2/denied", check=False)
    assert denied.returncode != 0, "read-only share accepted a write"
    nsenter(child, "test \"$(cat /tmp/source.txt)\" = 'read-write source'")
    nsenter(child, "printf persistent > /tmp/persisted")
    assert (read_write / "persisted").read_text() == "persistent"

    control.close()
    ready.close()
    process.wait(timeout=5)
    assert not pathlib.Path("/tmp2").exists(), "Workspace destination escaped onto host"

    process, control, ready = start(policy((5, "read-write", tmp_source, "/foobar")))
    response = ready.recv(32)
    if response != b"ready\n":
        process.wait(timeout=5)
        raise AssertionError(process.stderr.read())
    child = namespace_child(process)
    nsenter(child, "test \"$(cat /foobar/source.txt)\" = 'tmp-backed source'")
    nsenter(child, "printf persistent > /foobar/persisted")
    assert (tmp_source / "persisted").read_text() == "persistent"
    control.close()
    ready.close()
    process.wait(timeout=5)

    symlink = root / "symlink"
    symlink.symlink_to(read_only, target_is_directory=True)
    process, control, ready = start(policy((3, "read-only", symlink, "/tmp")))
    assert ready.recv(32) == b"", "symlink share unexpectedly reached readiness"
    assert process.wait(timeout=5) != 0
    control.close()
    ready.close()

    pinned = root / "pinned"
    replacement = root / "replacement"
    pinned.mkdir()
    replacement.mkdir()
    (pinned / "identity").write_text("pinned\n")
    (replacement / "identity").write_text("replacement\n")
    process, control, ready = start(policy((4, "read-only", pinned, "/tmp")))
    assert ready.recv(32) == b"ready\n"
    child = namespace_child(process)
    pinned.rename(root / "original-moved")
    replacement.rename(pinned)
    mounted_identity = nsenter(child, "cat /tmp/identity").stdout
    assert mounted_identity == "pinned\n", mounted_identity
    control.close()
    ready.close()
    process.wait(timeout=5)
finally:
    shutil.rmtree(root)
    if "tmp_source" in locals():
        shutil.rmtree(tmp_source)

print("Outpost Workspace folder-share probe passed")
PY
