#!/bin/sh
set -eux

dnf -y install epel-release
crb enable
dnf -y install \
    alsa-utils curl desktop-file-utils firefox gcc git gnome-software gnome-text-editor \
    gtk4-devel libdrm-devel pam-devel \
    libinput-devel pipewire-devel clang-devel libseat-devel libxkbcommon-devel mesa-libGLES mesa-libgbm-devel pixman-devel \
    nautilus NetworkManager nftables pkgconf-pkg-config \
    policycoreutils-python-utils selinux-policy-devel \
    ptyxis ripgrep rsync systemd-devel wayland-devel wireplumber \
    xdg-desktop-portal xdg-desktop-portal-gtk at-spi2-core
dnf -y install "kernel-modules-$(uname -r)"

for application in firefox gnome-text-editor nautilus ptyxis; do
    command -v "$application" >/dev/null
done
command -v nmcli >/dev/null
command -v wpctl >/dev/null
command -v update-desktop-database >/dev/null
test -f "/lib/modules/$(uname -r)/kernel/sound/virtio/virtio_snd.ko.xz"

rpm -q alsa-utils NetworkManager desktop-file-utils nftables pam-devel \
    policycoreutils-python-utils selinux-policy-devel wireplumber \
    xdg-desktop-portal xdg-desktop-portal-gtk at-spi2-core

install -d -o outpost -g outpost /home/outpost/.config
touch /home/outpost/.config/gnome-initial-setup-done
chown outpost:outpost /home/outpost/.config/gnome-initial-setup-done

if [ ! -x /home/outpost/.cargo/bin/cargo ]; then
    su - outpost -c \
        "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal"
fi
su - outpost -c \
    '. "$HOME/.cargo/env" && rustup default stable && rustup component add clippy rustfmt'

printf '%s:%s\n' outpost outpost | chpasswd
systemctl set-default multi-user.target
printf '%s\n' 'Rocky Linux desktop base prepared for Outpost' \
    >/etc/outpost-qemu-base
cloud-init clean --logs --machine-id
