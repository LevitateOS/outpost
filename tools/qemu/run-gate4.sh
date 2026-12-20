#!/bin/sh
set -eux

project_dir=/home/outpost/src
cd "$project_dir"
. /home/outpost/.cargo/env

cargo build --release --manifest-path crates/outpost-compositor/Cargo.toml --locked
cargo build --release --manifest-path crates/outpost-shell/Cargo.toml --locked
cargo build --release --manifest-path crates/outpost-platform/Cargo.toml --locked
cargo build --release --manifest-path crates/outpost-workspace/Cargo.toml --locked
cargo build --release --manifest-path applications/editor/Cargo.toml --locked
cargo build --release --manifest-path applications/minesweeper/Cargo.toml --locked
cargo build --release --manifest-path applications/pinball/Cargo.toml --locked
cargo build --release --manifest-path applications/solitaire/Cargo.toml --locked

sudo install -m 0755 \
    crates/outpost-compositor/target/release/outpost-compositor \
    /usr/local/bin/outpost-compositor
sudo install -m 0755 \
    crates/outpost-shell/target/release/outpost-shell \
    /usr/local/bin/outpost-shell
sudo install -m 0755 \
    crates/outpost-platform/target/release/outpost-extensionctl \
    /usr/local/bin/outpost-extensionctl
sudo install -m 0755 \
    crates/outpost-platform/target/release/outpost-example-extension \
    /usr/libexec/outpost-example-extension
sudo install -o root -g root -m 4755 \
    crates/outpost-workspace/target/release/outpost-workspace-launcher \
    /usr/local/bin/outpost-workspace-launcher
sudo install -m 0755 \
    crates/outpost-workspace/target/release/outpost-workspace-supervisor \
    /usr/local/bin/outpost-workspace-supervisor
sudo install -d /usr/libexec/outpost/ptyxis-compat
sudo install -m 0755 \
    crates/outpost-workspace/target/release/outpost-ptyxis-scope \
    /usr/libexec/outpost/ptyxis-compat/systemd-run
sudo install -m 0755 \
    crates/outpost-workspace/target/release/outpost-network-broker \
    /usr/local/sbin/outpost-network-broker
sudo install -m 0755 \
    applications/editor/target/release/outpost-editor \
    /usr/local/bin/outpost-editor
sudo install -m 0755 \
    applications/minesweeper/target/release/outpost-minesweeper \
    /usr/local/bin/outpost-minesweeper
sudo install -m 0755 \
    applications/pinball/target/release/outpost-pinball \
    /usr/local/bin/outpost-pinball
sudo install -m 0755 \
    applications/solitaire/target/release/outpost-solitaire \
    /usr/local/bin/outpost-solitaire
sudo install -d /usr/share/applications
sudo install -m 0644 \
    applications/editor/data/org.resf.Outpost.Editor.desktop \
    /usr/share/applications/org.resf.Outpost.Editor.desktop
sudo install -m 0644 \
    applications/minesweeper/data/org.resf.Outpost.Minesweeper.desktop \
    /usr/share/applications/org.resf.Outpost.Minesweeper.desktop
sudo install -m 0644 \
    applications/pinball/data/org.resf.Outpost.Pinball.desktop \
    /usr/share/applications/org.resf.Outpost.Pinball.desktop
sudo install -m 0644 \
    applications/solitaire/data/org.resf.Outpost.Solitaire.desktop \
    /usr/share/applications/org.resf.Outpost.Solitaire.desktop
sudo update-desktop-database /usr/share/applications
sudo install -d /usr/share/icons/hicolor/scalable/apps
sudo install -m 0644 \
    crates/outpost-shell/resources/icons/scalable/apps/outpost-editor.svg \
    /usr/share/icons/hicolor/scalable/apps/outpost-editor.svg
sudo install -m 0644 \
    crates/outpost-shell/resources/icons/scalable/apps/outpost-minesweeper.svg \
    /usr/share/icons/hicolor/scalable/apps/outpost-minesweeper.svg
sudo install -m 0644 \
    crates/outpost-shell/resources/icons/scalable/apps/outpost-pinball.svg \
    /usr/share/icons/hicolor/scalable/apps/outpost-pinball.svg
sudo install -m 0644 \
    crates/outpost-shell/resources/icons/scalable/apps/outpost-solitaire.svg \
    /usr/share/icons/hicolor/scalable/apps/outpost-solitaire.svg
sudo install -d /usr/share/outpost/extensions
sudo install -m 0644 \
    platform/extensions/org.resf.outpost.Example.toml \
    /usr/share/outpost/extensions/org.resf.outpost.Example.toml

sudo install -d /usr/share/xdg-desktop-portal
sudo tee /usr/share/xdg-desktop-portal/outpost-portals.conf >/dev/null <<'EOF'
[preferred]
default=gtk
EOF

sudo tee /etc/systemd/system/outpost-session.service >/dev/null <<'EOF'
[Unit]
Description=Outpost direct Smithay Wayland session
After=systemd-logind.service systemd-user-sessions.service
Conflicts=getty@tty1.service gdm.service

[Service]
Type=simple
User=outpost
PAMName=login
TTYPath=/dev/tty1
StandardInput=tty-force
StandardOutput=journal
StandardError=journal
TTYReset=yes
TTYVHangup=yes
TTYVTDisallocate=yes
SupplementaryGroups=video render input
Environment=LIBSEAT_BACKEND=logind
Environment=XDG_RUNTIME_DIR=/run/user/1000
Environment=XDG_SESSION_TYPE=wayland
Environment=XDG_CURRENT_DESKTOP=Outpost
Environment=XDG_SESSION_DESKTOP=outpost
ExecStart=/usr/local/bin/outpost-compositor
Restart=on-failure
RestartSec=1

[Install]
WantedBy=graphical.target
EOF

sudo tee /etc/systemd/system/outpost-network-broker.service >/dev/null <<'EOF'
[Unit]
Description=Outpost fixed Workspace network broker
Before=outpost-session.service

[Service]
Type=simple
Environment=OUTPOST_NETWORK_BROKER_UID=1000
ExecStart=/usr/local/sbin/outpost-network-broker
Restart=on-failure
RestartSec=1
NoNewPrivileges=true
CapabilityBoundingSet=CAP_CHOWN CAP_NET_ADMIN CAP_SYS_ADMIN
RestrictAddressFamilies=AF_UNIX AF_NETLINK AF_INET AF_INET6
PrivateTmp=true
ProtectHome=true
ProtectSystem=full

[Install]
WantedBy=graphical.target
EOF

sudo systemctl daemon-reload
sudo systemctl enable outpost-network-broker.service
sudo systemctl enable outpost-session.service
