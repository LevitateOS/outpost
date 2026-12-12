#!/bin/sh
set -eux

project_dir=/home/outpost/src
cd "$project_dir"
. /home/outpost/.cargo/env

./tests/check-foundation.sh
./tests/check-experience.sh
./tests/check-architecture.sh
./tests/check-runtime.sh
./tests/check-editor.sh
./tools/qemu/run-gate4.sh
