#!/bin/sh
set -eux

project_dir=/home/outpost/src
cd "$project_dir"
. /home/outpost/.cargo/env

cargo build --release --manifest-path crates/outpost-compositor/Cargo.toml --locked
cargo build --release --manifest-path crates/outpost-shell/Cargo.toml --locked
cargo build --release --manifest-path crates/outpost-platform/Cargo.toml --locked
cargo build --release --manifest-path crates/outpost-workspace/Cargo.toml --locked
cargo build --release --manifest-path crates/outpost-login-manager/Cargo.toml --locked
cargo build --release --manifest-path crates/outpost-greeter/Cargo.toml --locked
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
    crates/outpost-login-manager/target/release/outpost-login-manager \
    /usr/local/sbin/outpost-login-manager
sudo install -m 0755 \
    crates/outpost-greeter/target/release/outpost-greeter \
    /usr/local/bin/outpost-greeter
sudo install -d /usr/share/outpost /usr/share/outpost/backgrounds
sudo install -m 0644 design/solar/CREDITS.md /usr/share/outpost/SOLAR-CREDITS.md
sudo install -m 0644 \
    design/backgrounds/summary-wallpaper.png \
    /usr/share/outpost/summary-wallpaper.png
sudo install -m 0644 \
    design/backgrounds/summary-wallpaper.png \
    design/backgrounds/workspace-wallpaper.png \
    design/backgrounds/aurora-fold.png \
    design/backgrounds/ember-reach.png \
    design/backgrounds/moonstone-drift.png \
    design/backgrounds/graphite-current.png \
    design/backgrounds/solar-veil.png \
    design/backgrounds/violet-strata.png \
    design/backgrounds/tidal-glass.png \
    design/backgrounds/moss-circuit.png \
    design/backgrounds/frontier-signal.png \
    design/backgrounds/canyon-relay.png \
    design/backgrounds/moonlit-homestead.png \
    design/backgrounds/dustline-depot.png \
    design/backgrounds/stormwatch-mesa.png \
    design/backgrounds/frostline-station.png \
    design/backgrounds/icebound-beacon.png \
    design/backgrounds/orbital-frontier.png \
    design/backgrounds/red-planet-relay.png \
    design/backgrounds/storm-coast-array.png \
    design/backgrounds/violet-solar-ranch.png \
    design/backgrounds/copperline-convoy.png \
    design/backgrounds/horizon-beacon.png \
    design/backgrounds/basin-grid.png \
    design/backgrounds/last-light-porch.png \
    design/backgrounds/skybridge-crossing.png \
    design/backgrounds/nomad-trail.png \
    /usr/share/outpost/backgrounds/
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

sudo useradd --system --home-dir /var/lib/outpost-greeter --create-home \
    --shell /usr/sbin/nologin --groups video,render,input outpost-greeter 2>/dev/null || true
sudo install -d -m 0755 /var/lib/outpost
sudo install -d -o outpost-greeter -g outpost-greeter -m 0750 /var/lib/outpost-greeter
sudo install -d -m 0755 /usr/share/wayland-sessions /etc/outpost /etc/systemd/journald.conf.d
sudo install -m 0644 platform/login-manager/outpost.desktop \
    /usr/share/wayland-sessions/outpost.desktop
sudo install -m 0644 platform/login-manager/login-manager.conf \
    /etc/outpost/login-manager.conf
sudo install -m 0644 platform/login-manager/outpost.service /etc/pam.d/outpost
sudo install -m 0644 platform/login-manager/outpost-smartcard.service \
    /etc/pam.d/outpost-smartcard
sudo install -m 0644 platform/login-manager/outpost-greeter.pam /etc/pam.d/outpost-greeter
sudo install -m 0644 platform/login-manager/outpost-login-manager.service \
    /etc/systemd/system/outpost-login-manager.service
sudo install -m 0644 platform/login-manager/journald-outpost.conf \
    /etc/systemd/journald.conf.d/outpost.conf
sudo install -d -m 0755 /usr/share/outpost/selinux
sudo install -m 0644 platform/login-manager/selinux/outpost-login-manager.fc \
    /usr/share/outpost/selinux/outpost-login-manager.fc
sudo install -m 0644 platform/login-manager/selinux/outpost_login_manager.te \
    platform/login-manager/selinux/outpost_login_manager.if \
    /usr/share/outpost/selinux/
sudo sh platform/login-manager/selinux/install-contexts.sh

sudo systemctl disable --now outpost-session.service outpost-network-broker.service 2>/dev/null || true
sudo rm -f /etc/systemd/system/outpost-session.service \
    /etc/systemd/system/outpost-network-broker.service

sudo systemctl daemon-reload
sudo systemctl enable outpost-login-manager.service
sudo systemctl set-default graphical.target
