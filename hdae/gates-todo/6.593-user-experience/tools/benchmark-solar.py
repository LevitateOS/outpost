#!/usr/bin/env python3
"""Offscreen Solar benchmark using the production pixel protocol on Linux."""
import argparse
import json
import os
import resource
import select
import statistics
import struct
import subprocess
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('binary', help='candidate compositor; never installs or restarts the desktop')
parser.add_argument('--width', type=int, default=1920)
parser.add_argument('--height', type=int, default=1080)
parser.add_argument('--frames', type=int, default=32)
args = parser.parse_args()
size = args.width * args.height * 4
if not (0 < args.width <= 8192 and 0 < args.height <= 8192
        and size <= 3840 * 2160 * 4 and 8 <= args.frames <= 1000):
    parser.error('invalid bounded viewport or frame count')
fd = os.memfd_create('outpost-solar-benchmark', os.MFD_CLOEXEC | os.MFD_ALLOW_SEALING)
if fd != 3:
    raise RuntimeError('run with no inherited descriptors other than stdin/stdout/stderr')
os.ftruncate(fd, 3840 * 2160 * 4)

def limits():
    resource.setrlimit(resource.RLIMIT_AS, (2 * 1024**3, 2 * 1024**3))

child = subprocess.Popen(
    [os.path.abspath(args.binary), '--screensaver-renderer'],
    stdin=subprocess.PIPE, stdout=subprocess.PIPE, pass_fds=(fd,),
    env={'LANG': 'C.UTF-8', 'HOME': '/nonexistent', 'MALLOC_ARENA_MAX': '2'},
    preexec_fn=limits,
)
try:
    for stamp in [8, 40, 120, 236, 350, 475, 600, 1100, 1250]:
        samples = []
        for frame in range(args.frames):
            begin = time.monotonic()
            child.stdin.write(struct.pack('<IIIQB3x', args.width, args.height, 5,
                                          stamp * 1000 + frame * 17, 0))
            child.stdin.flush()
            if not select.select([child.stdout], [], [], 30)[0]:
                raise RuntimeError('renderer frame timeout')
            reply = child.stdout.read(8)
            if len(reply) != 8 or struct.unpack('<Q', reply)[0] != size:
                raise RuntimeError('renderer exited or returned an invalid frame')
            if frame >= 4:
                samples.append((time.monotonic() - begin) * 1000)
        with open(f'/proc/{child.pid}/status') as status:
            memory = {line.split(':', 1)[0]: line.split(':', 1)[1].strip()
                      for line in status if line.startswith(('VmSize:', 'VmRSS:', 'VmPeak:'))}
        print(json.dumps(dict(seconds=stamp, width=args.width, height=args.height,
                              samples=len(samples), mean_ms=statistics.mean(samples),
                              max_ms=max(samples), memory=memory)), flush=True)
finally:
    child.terminate()
    try:
        child.wait(timeout=5)
    except subprocess.TimeoutExpired:
        child.kill()
        child.wait()
    os.close(fd)
