#!/bin/sh
set -eux

project_dir=/home/outpost/src
cd "$project_dir"
. /home/outpost/.cargo/env

./tests/check-foundation.sh
./tests/check-experience.sh
cargo build --manifest-path prototypes/experience-gtk/Cargo.toml --locked

mkdir -p /home/outpost/.config/autostart
cat >/home/outpost/.config/autostart/outpost-gate2.desktop <<'EOF'
[Desktop Entry]
Type=Application
Name=Outpost Gate 2
Comment=Outpost experience and design-system checkpoint
Exec=/home/outpost/src/prototypes/experience-gtk/target/debug/outpost-experience-gtk
Terminal=false
X-GNOME-Autostart-enabled=true
EOF
