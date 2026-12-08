#!/bin/sh
set -eux

dnf -y group install 'Server with GUI'
dnf -y install curl gcc git gtk4-devel pkgconf-pkg-config rsync

install -d -o outpost -g outpost /home/outpost/.config
touch /home/outpost/.config/gnome-initial-setup-done
chown outpost:outpost /home/outpost/.config/gnome-initial-setup-done

if [ ! -x /home/outpost/.cargo/bin/cargo ]; then
    su - outpost -c \
        "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal"
fi
su - outpost -c \
    '. "$HOME/.cargo/env" && rustup default stable && rustup component add clippy'

cat >/etc/gdm/custom.conf <<'EOF'
[daemon]
AutomaticLoginEnable=True
AutomaticLogin=outpost
WaylandEnable=True
DefaultSession=gnome.desktop

[security]

[xdmcp]

[chooser]

[debug]
EOF

passwd -d outpost
systemctl enable gdm.service
systemctl set-default multi-user.target
printf '%s\n' 'Rocky Linux desktop base prepared for Outpost' \
    >/etc/outpost-qemu-base
cloud-init clean --logs --machine-id
