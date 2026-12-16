#!/usr/bin/env python3
"""Bounded Linux probe for the real Workspace launcher namespace contract."""

from __future__ import annotations

import errno
import os
import pathlib
import socket
import subprocess
import sys
import tempfile


def policy(profile: str, root: str, network: str, helper_dir: pathlib.Path) -> str:
    contents = (
        "version=2\n"
        "workspace=7\n"
        f"profile={profile}\n"
        f"root={root}\n"
        f"network={network}\n"
    )
    if profile != "host-access":
        contents += (
            f"share=4095:read-write:{os.fsencode(helper_dir).hex()}:"
            f"{os.fsencode('/outpost-probe').hex()}\n"
        )
    return contents


def run_case(
    launcher: pathlib.Path,
    profile: str,
    root: str,
    network: str,
    *,
    dnf_transaction: bool = False,
) -> dict[str, str]:
    with tempfile.TemporaryDirectory(prefix="outpost-namespace-probe-", dir="/var/tmp") as directory:
        helper = pathlib.Path(directory, "outpost-workspace-supervisor")
        helper.write_text(
            "#!/usr/bin/python3\n"
            "import ctypes, errno, os, socket, subprocess, sys\n"
            "os.write(int(os.environ['OUTPOST_WORKSPACE_READY_FD']), b'ready\\n')\n"
            "def fs_type(target):\n"
            "    for line in open('/proc/self/mountinfo'):\n"
            "        left, right = line.split(' - ', 1)\n"
            "        if left.split()[4] == target:\n"
            "            return right.split()[0]\n"
            "    return ''\n"
            "def mount_options(target):\n"
            "    for line in open('/proc/self/mountinfo'):\n"
            "        left, _ = line.split(' - ', 1)\n"
            "        fields = left.split()\n"
            "        if fields[4] == target:\n"
            "            return fields[5]\n"
            "    return ''\n"
            "probe = ('/var/tmp/.outpost-undeclared-probe' if os.environ.get('OUTPOST_PROBE_DISPOSABLE') == '1' else os.path.join(os.getcwd(), '.outpost-undeclared-probe'))\n"
            "try:\n"
            "    with open(probe, 'w') as stream:\n"
            "        stream.write('unexpected')\n"
            "    os.unlink(probe)\n"
            "    undeclared = 'writable'\n"
            "except OSError as error:\n"
            "    undeclared = f'denied-{error.errno}'\n"
            "private_marker = os.path.join(os.environ['HOME'], '.outpost-private-marker')\n"
            "private_marker_before = int(os.path.exists(private_marker))\n"
            "if os.environ.get('OUTPOST_PROBE_DISPOSABLE') == '1':\n"
            "    with open(private_marker, 'w') as stream:\n"
            "        stream.write('must disappear')\n"
            "try:\n"
            "    with open('/etc/.outpost-root-probe', 'w') as stream:\n"
            "        stream.write('root overlay')\n"
            "    os.unlink('/etc/.outpost-root-probe')\n"
            "    system_write = 'writable'\n"
            "except OSError as error:\n"
            "    system_write = f'denied-{error.errno}'\n"
            "disposable = os.environ.get('OUTPOST_PROBE_DISPOSABLE') == '1'\n"
            "sudo_marker = '/etc/.outpost-sudo-probe' if disposable else f'/tmp/.outpost-sudo-probe-{os.getpid()}'\n"
            "sudo_marker_before = int(os.path.exists(sudo_marker))\n"
            "sudo_result = subprocess.run(['sudo', '-n', 'id', '-u'], capture_output=True, text=True)\n"
            "sudo_status = sudo_result.returncode\n"
            "sudo_write = subprocess.run(['sudo', '-n', 'sh', '-c', f'echo elevated > {sudo_marker}'], capture_output=True, text=True)\n"
            "sudo_system_write = int(os.path.exists(sudo_marker))\n"
            "if not disposable and sudo_system_write:\n"
            "    subprocess.run(['sudo', '-n', 'rm', '-f', '--', sudo_marker], check=True)\n"
            "libc = ctypes.CDLL(None, use_errno=True)\n"
            "try:\n"
            "    host_net_fd = os.open('/proc/1/ns/net', os.O_RDONLY)\n"
            "    host_net_result = libc.setns(host_net_fd, 0x40000000)\n"
            "    host_net_enter = 'entered' if host_net_result == 0 else f'denied-{ctypes.get_errno()}'\n"
            "    os.close(host_net_fd)\n"
            "except OSError as error:\n"
            "    host_net_enter = f'denied-{error.errno}'\n"
            "namespace_result = libc.unshare(0x00020000)\n"
            "namespace_create = 'created' if namespace_result == 0 else f'denied-{ctypes.get_errno()}'\n"
            "status = dict(line.split(':', 1) for line in open('/proc/self/status') if ':' in line)\n"
            "print(f'uid={os.getuid()}')\n"
            "print(f'pid={os.getpid()}')\n"
            "print(f'hostname={socket.gethostname()}')\n"
            "print(f\"netns={os.readlink('/proc/self/ns/net')}\")\n"
            "print(f\"userns={os.readlink('/proc/self/ns/user')}\")\n"
            "print(f\"pidns={os.readlink('/proc/self/ns/pid')}\")\n"
            "print(f\"uidmap={open('/proc/self/uid_map').read().split()}\")\n"
            "print(f\"homefs={fs_type(os.environ['HOME'])}\")\n"
            "print(f\"tmpfs={fs_type('/tmp')}\")\n"
            "print(f\"vartmpfs={fs_type('/var/tmp')}\")\n"
            "print(f\"shmfs={fs_type('/dev/shm')}\")\n"
            "print(f\"runtimefs={fs_type(os.environ['XDG_RUNTIME_DIR'])}\")\n"
            "print(f'private-marker-before={private_marker_before}')\n"
            "print(f\"rootopts={mount_options('/')}\")\n"
            "print(f'undeclared={undeclared}')\n"
            "print(f'system-write={system_write}')\n"
            "print(f'sudo={sudo_status}')\n"
            "print(f\"sudo-uid={sudo_result.stdout.strip()}\")\n"
            "print(f\"sudo-detail={sudo_result.stderr.strip().replace('=', ':').replace(chr(10), ' | ')}\")\n"
            "print(f'sudo-write={sudo_write.returncode}')\n"
            "print(f'sudo-marker-before={sudo_marker_before}')\n"
            "print(f\"sudo-system-write={sudo_system_write}\")\n"
            "print(f\"devices={','.join(sorted(os.listdir('/dev')))}\")\n"
            "for label_path in ['/', '/etc/shadow', '/usr/bin/sudo']:\n"
            "    try:\n"
            "        label = os.getxattr(label_path, 'security.selinux').decode().rstrip(chr(0))\n"
            "    except OSError as error:\n"
            "        label = f'error-{error.errno}'\n"
            "    print(f'selinux-{label_path.replace(chr(47), chr(95))}={label}')\n"
            "print(f\"host-root-readable={int(os.access('/root', os.R_OK))}\")\n"
            "print(f'host-net-enter={host_net_enter}')\n"
            "print(f'namespace-create={namespace_create}')\n"
            "print(f\"caps={status['CapInh'].strip()}:{status['CapPrm'].strip()}:{status['CapEff'].strip()}:{status['CapAmb'].strip()}\")\n"
            "print(f\"nnp={status['NoNewPrivs'].strip()}\")\n"
            "if os.environ.get('OUTPOST_PROBE_DNF') == '1':\n"
            "    dnf = subprocess.run(['sudo', '-n', 'dnf', '-y', '--setopt=install_weak_deps=False', 'install', 'tree'], capture_output=True, text=True)\n"
            "    print(f'dnf={dnf.returncode}')\n"
            "    print(f\"dnf-installed={subprocess.run(['rpm', '-q', 'tree'], stdout=subprocess.DEVNULL).returncode == 0}\")\n"
            "    print(f\"dnf-detail={dnf.stderr.strip().replace('=', ':').replace(chr(10), ' | ')}\")\n"
            "sys.stdout.flush()\n"
            "os._exit(0)\n"
        )
        helper.chmod(0o755)
        parent, child = socket.socketpair(socket.AF_UNIX, socket.SOCK_DGRAM)
        ready_parent, ready_child = socket.socketpair(socket.AF_UNIX, socket.SOCK_STREAM)
        environment = os.environ.copy()
        environment.update(
            {
                "PATH": (
                    f"/outpost-probe:{environment['PATH']}"
                    if profile != "host-access"
                    else f"{directory}:{environment['PATH']}"
                ),
                "OUTPOST_WORKSPACE_CONTROL_FD": str(child.fileno()),
                "OUTPOST_WORKSPACE_READY_FD": str(ready_child.fileno()),
                "OUTPOST_WORKSPACE_POLICY": policy(
                    profile, root, network, pathlib.Path(directory)
                ),
                "HOME": environment["HOME"],
                "XDG_RUNTIME_DIR": f"/run/user/{os.getuid()}",
                "OUTPOST_PROBE_DISPOSABLE": "1" if profile != "host-access" else "0",
                "OUTPOST_PROBE_DNF": "1" if dnf_transaction else "0",
                "OUTPOST_TEST_WORKSPACE_SUPERVISOR": (
                    "/outpost-probe/outpost-workspace-supervisor"
                    if profile != "host-access"
                    else str(helper)
                ),
            }
        )
        process = subprocess.Popen(
            [launcher],
            env=environment,
            pass_fds=(child.fileno(), ready_child.fileno()),
            text=True,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
        )
        try:
            stdout, stderr = process.communicate(timeout=300 if dnf_transaction else 20)
        except subprocess.TimeoutExpired as error:
            process.kill()
            process.wait()
            raise AssertionError(
                f"launcher timed out for {profile}/{root}/{network}: "
                f"stdout={error.stdout!r} stderr={error.stderr!r}"
            ) from error
        parent.close()
        child.close()
        ready_parent.close()
        ready_child.close()
        if process.returncode != 0:
            raise AssertionError(
                f"launcher failed for {profile}/{root}/{network}: "
                f"{stderr.strip()}"
            )
        return dict(line.split("=", 1) for line in stdout.splitlines())


def main() -> None:
    if sys.platform != "linux":
        print("Workspace namespace probe requires Linux", file=sys.stderr)
        raise SystemExit(77)
    launcher = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "")
    if not launcher.is_file():
        raise SystemExit("usage: workspace-namespace-probe.py PATH_TO_LAUNCHER")

    host_net = os.readlink("/proc/self/ns/net")
    host_pid = os.readlink("/proc/self/ns/pid")
    host_user = os.readlink("/proc/self/ns/user")

    host = run_case(launcher, "host-access", "blocked", "enabled")
    assert host["uid"] == str(os.getuid()), host
    assert host["nnp"] == "1", host
    assert host["netns"] == host_net, host
    assert host["userns"] == host_user, host
    assert host["pidns"] == host_pid, host
    assert host["undeclared"] == "writable", host
    assert host["sudo"] != "0", host
    assert host["namespace-create"] == f"denied-{errno.EPERM}", host
    assert host["caps"] == "0000000000000000:" * 3 + "0000000000000000", host

    host_root = run_case(launcher, "host-access", "allowed", "enabled")
    assert host_root["uid"] == str(os.getuid()), host_root
    assert host_root["nnp"] == "0", host_root
    assert host_root["netns"] == host_net, host_root
    assert host_root["userns"] == host_user, host_root
    assert host_root["pidns"] == host_pid, host_root
    assert host_root["sudo"] == "0", host_root
    assert host_root["sudo-uid"] == "0", host_root
    assert host_root["sudo-write"] == "0", host_root

    host_namespace_root = run_case(launcher, "host-access", "allowed", "disabled")
    assert host_namespace_root["uid"] == str(os.getuid()), host_namespace_root
    assert host_namespace_root["nnp"] == "0", host_namespace_root
    assert host_namespace_root["netns"] != host_net, host_namespace_root
    assert host_namespace_root["userns"] == host_user, host_namespace_root
    assert host_namespace_root["pidns"] == host_pid, host_namespace_root
    assert host_namespace_root["uidmap"] == "['0', '0', '4294967295']", host_namespace_root
    assert host_namespace_root["undeclared"] == "writable", host_namespace_root
    assert host_namespace_root["host-root-readable"] == "0", host_namespace_root
    assert host_namespace_root["host-net-enter"] in {
        f"denied-{errno.EPERM}",
        f"denied-{errno.EACCES}",
    }, host_namespace_root
    assert host_namespace_root["namespace-create"] == f"denied-{errno.EPERM}", host_namespace_root

    ephemeral = run_case(launcher, "ephemeral", "blocked", "disabled")
    assert ephemeral["uid"] == str(os.getuid()), ephemeral
    assert ephemeral["pid"] == "1", ephemeral
    assert ephemeral["hostname"] == "outpost-workspace-7", ephemeral
    assert ephemeral["nnp"] == "1", ephemeral
    assert ephemeral["netns"] != host_net, ephemeral
    assert ephemeral["userns"] == host_user, ephemeral
    assert ephemeral["pidns"] != host_pid, ephemeral
    assert ephemeral["homefs"] == "tmpfs", ephemeral
    assert ephemeral["tmpfs"] == "tmpfs", ephemeral
    assert ephemeral["vartmpfs"] == "tmpfs", ephemeral
    assert ephemeral["shmfs"] == "tmpfs", ephemeral
    assert ephemeral["runtimefs"] == "tmpfs", ephemeral
    assert ephemeral["private-marker-before"] == "0", ephemeral
    assert ephemeral["rootopts"].split(",")[0] == "rw", ephemeral
    assert ephemeral["undeclared"] == "writable", ephemeral
    assert ephemeral["system-write"] == f"denied-{errno.EACCES}", ephemeral
    assert ephemeral["sudo"] != "0", ephemeral
    assert ephemeral["namespace-create"] == f"denied-{errno.EPERM}", ephemeral
    assert ephemeral["caps"] == "0000000000000000:" * 3 + "0000000000000000", ephemeral
    ephemeral_restarted = run_case(launcher, "ephemeral", "blocked", "disabled")
    assert ephemeral_restarted["private-marker-before"] == "0", ephemeral_restarted
    assert ephemeral_restarted["sudo-marker-before"] == "0", ephemeral_restarted

    ephemeral_root = run_case(launcher, "ephemeral", "allowed", "disabled")
    assert ephemeral_root["uid"] == str(os.getuid()), ephemeral_root
    assert ephemeral_root["nnp"] == "0", ephemeral_root
    assert ephemeral_root["sudo"] == "0", ephemeral_root
    assert ephemeral_root["sudo-uid"] == "0", ephemeral_root
    assert ephemeral_root["sudo-write"] == "0", ephemeral_root
    assert ephemeral_root["sudo-system-write"] == "1", ephemeral_root
    ephemeral_root_restarted = run_case(launcher, "ephemeral", "allowed", "disabled")
    assert ephemeral_root_restarted["private-marker-before"] == "0", ephemeral_root_restarted
    assert ephemeral_root_restarted["sudo-marker-before"] == "0", ephemeral_root_restarted

    assert subprocess.run(
        ["rpm", "-q", "tree"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL
    ).returncode != 0
    ephemeral_dnf = run_case(
        launcher, "ephemeral", "allowed", "enabled", dnf_transaction=True
    )
    assert ephemeral_dnf["dnf"] == "0", ephemeral_dnf
    assert ephemeral_dnf["dnf-installed"] == "True", ephemeral_dnf
    assert subprocess.run(
        ["rpm", "-q", "tree"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL
    ).returncode != 0, ephemeral_dnf

    sandboxed_root = run_case(launcher, "sandboxed", "allowed", "disabled")
    assert sandboxed_root["uid"] == str(os.getuid()), sandboxed_root
    assert sandboxed_root["pid"] == "1", sandboxed_root
    assert sandboxed_root["nnp"] == "0", sandboxed_root
    assert sandboxed_root["netns"] != host_net, sandboxed_root
    assert sandboxed_root["pidns"] != host_pid, sandboxed_root
    assert sandboxed_root["userns"] == host_user, sandboxed_root
    assert sandboxed_root["homefs"] == "tmpfs", sandboxed_root
    assert sandboxed_root["tmpfs"] == "tmpfs", sandboxed_root
    assert sandboxed_root["vartmpfs"] == "tmpfs", sandboxed_root
    assert sandboxed_root["shmfs"] == "tmpfs", sandboxed_root
    assert sandboxed_root["runtimefs"] == "tmpfs", sandboxed_root
    assert sandboxed_root["private-marker-before"] == "0", sandboxed_root
    assert "ro" in sandboxed_root["rootopts"].split(","), sandboxed_root
    assert sandboxed_root["undeclared"] == "writable", sandboxed_root
    assert sandboxed_root["system-write"] == f"denied-{errno.EROFS}", sandboxed_root
    assert sandboxed_root["namespace-create"] == f"denied-{errno.EPERM}", sandboxed_root
    assert sandboxed_root["sudo"] == "0", sandboxed_root
    assert sandboxed_root["sudo-uid"] == "0", sandboxed_root
    assert sandboxed_root["sudo-write"] != "0", sandboxed_root
    assert sandboxed_root["sudo-system-write"] == "0", sandboxed_root
    allowed_devices = {"dri", "fd", "full", "null", "ptmx", "pts", "random", "shm", "stderr", "stdin", "stdout", "tty", "urandom", "zero"}
    assert set(sandboxed_root["devices"].split(",")) <= allowed_devices, sandboxed_root
    sandboxed_restarted = run_case(launcher, "sandboxed", "allowed", "disabled")
    assert sandboxed_restarted["private-marker-before"] == "0", sandboxed_restarted

    print("Outpost Workspace namespace probe passed")


if __name__ == "__main__":
    main()
