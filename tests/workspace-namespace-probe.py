#!/usr/bin/env python3
"""Bounded Linux probe for the real Workspace launcher namespace contract."""

from __future__ import annotations

import os
import pathlib
import socket
import subprocess
import sys
import tempfile


def policy(profile: str, root: str, network: str) -> str:
    return (
        "version=1\n"
        "workspace=7\n"
        f"profile={profile}\n"
        f"root={root}\n"
        f"network={network}\n"
    )


def run_case(launcher: pathlib.Path, profile: str, root: str, network: str) -> dict[str, str]:
    probe_parent = pathlib.Path.cwd() / "target"
    probe_parent.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory(
        prefix="outpost-namespace-probe-", dir=probe_parent
    ) as directory:
        helper = pathlib.Path(directory, "outpost-workspace-supervisor")
        helper.write_text(
            "#!/usr/bin/python3\n"
            "import os, socket\n"
            "os.write(int(os.environ['OUTPOST_WORKSPACE_READY_FD']), b'ready\\n')\n"
            "def fs_type(target):\n"
            "    for line in open('/proc/self/mountinfo'):\n"
            "        left, right = line.split(' - ', 1)\n"
            "        if left.split()[4] == target:\n"
            "            return right.split()[0]\n"
            "    return ''\n"
            "status = dict(line.split(':', 1) for line in open('/proc/self/status') if ':' in line)\n"
            "print(f'uid={os.getuid()}')\n"
            "print(f'pid={os.getpid()}')\n"
            "print(f'hostname={socket.gethostname()}')\n"
            "print(f\"netns={os.readlink('/proc/self/ns/net')}\")\n"
            "print(f\"pidns={os.readlink('/proc/self/ns/pid')}\")\n"
            "print(f\"homefs={fs_type(os.environ['HOME'])}\")\n"
            "print(f\"tmpfs={fs_type('/tmp')}\")\n"
            "print(f\"nnp={status['NoNewPrivs'].strip()}\")\n"
        )
        helper.chmod(0o755)
        parent, child = socket.socketpair(socket.AF_UNIX, socket.SOCK_DGRAM)
        ready_parent, ready_child = socket.socketpair(socket.AF_UNIX, socket.SOCK_STREAM)
        environment = os.environ.copy()
        environment.update(
            {
                "PATH": f"{directory}:{environment['PATH']}",
                "OUTPOST_WORKSPACE_CONTROL_FD": str(child.fileno()),
                "OUTPOST_WORKSPACE_READY_FD": str(ready_child.fileno()),
                "OUTPOST_WORKSPACE_POLICY": policy(profile, root, network),
                "HOME": "/tmp/outpost-probe-home",
                "XDG_RUNTIME_DIR": f"/run/user/{os.getuid()}",
            }
        )
        completed = subprocess.run(
            [launcher],
            env=environment,
            pass_fds=(child.fileno(), ready_child.fileno()),
            text=True,
            capture_output=True,
        )
        parent.close()
        child.close()
        ready_parent.close()
        ready_child.close()
        if completed.returncode != 0:
            raise AssertionError(
                f"launcher failed for {profile}/{root}/{network}: "
                f"{completed.stderr.strip()}"
            )
        return dict(line.split("=", 1) for line in completed.stdout.splitlines())


def main() -> None:
    if sys.platform != "linux":
        print("Workspace namespace probe requires Linux", file=sys.stderr)
        raise SystemExit(77)
    launcher = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "")
    if not launcher.is_file():
        raise SystemExit("usage: workspace-namespace-probe.py PATH_TO_LAUNCHER")

    host_net = os.readlink("/proc/self/ns/net")
    host_pid = os.readlink("/proc/self/ns/pid")

    host = run_case(launcher, "host-access", "blocked", "enabled")
    assert host["uid"] == str(os.getuid()), host
    assert host["nnp"] == "1", host
    assert host["netns"] == host_net, host
    assert host["pidns"] == host_pid, host

    ephemeral = run_case(launcher, "ephemeral", "blocked", "disabled")
    assert ephemeral["uid"] == str(os.getuid()), ephemeral
    assert ephemeral["pid"] == "1", ephemeral
    assert ephemeral["hostname"] == "outpost-workspace-7", ephemeral
    assert ephemeral["nnp"] == "1", ephemeral
    assert ephemeral["netns"] != host_net, ephemeral
    assert ephemeral["pidns"] != host_pid, ephemeral
    assert ephemeral["homefs"] == "tmpfs", ephemeral
    assert ephemeral["tmpfs"] == "tmpfs", ephemeral

    sandboxed_root = run_case(launcher, "sandboxed", "allowed", "disabled")
    assert sandboxed_root["uid"] == "0", sandboxed_root
    assert sandboxed_root["pid"] == "1", sandboxed_root
    assert sandboxed_root["nnp"] == "0", sandboxed_root
    assert sandboxed_root["netns"] != host_net, sandboxed_root
    assert sandboxed_root["pidns"] != host_pid, sandboxed_root
    assert sandboxed_root["homefs"] == "tmpfs", sandboxed_root

    print("Outpost Workspace namespace probe passed")


if __name__ == "__main__":
    main()
