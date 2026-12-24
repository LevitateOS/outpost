#!/bin/sh
set -eux

cd /home/outpost/src
: "${OUTPOST_RPM_RELEASE:?harness must identify the source snapshot}"
package=/home/outpost/outpost-test.rpm
if [ ! -f "$package" ]; then
    sudo dnf -y install rpm-build dnf-plugins-core
    sudo dnf -y builddep packaging/outpost.spec
    # Use the same distribution toolchain and native build as make qemu-rpm.
    export PATH=/usr/bin:/bin
    OUTPOST_RPM_SOURCE_TAR=/home/outpost/source.tar make rpm
    built_rpm="$(pwd)/outpost-0.1.0-$OUTPOST_RPM_RELEASE.el10.aarch64.rpm"
    test -f "$built_rpm"
    cp "$built_rpm" "$package"
fi
expected=$(rpm -qp --qf '%{NAME}-%{VERSION}-%{RELEASE}.%{ARCH}' "$package")
test "$(rpm -qp --qf '%{NAME}' "$package")" = outpost
test "$(rpm -qp --qf '%{ARCH}' "$package")" = "$(uname -m)"
case "$(rpm -qp --qf '%{RELEASE}' "$package")" in
    "$OUTPOST_RPM_RELEASE".el10) ;;
    *) echo 'RPM does not match the requested source snapshot' >&2; exit 1 ;;
esac
sudo systemctl stop outpost-login-manager.service 2>/dev/null || true
sudo systemctl disable --now outpost-session.service outpost-network-broker.service 2>/dev/null || true
sudo rm -f /etc/systemd/system/outpost-session.service \
    /etc/systemd/system/outpost-network-broker.service \
    /etc/systemd/system/outpost-login-manager.service
sudo dnf -y install "$package"
# Commit hashes are not monotonically ordered RPM releases; branch redeploys
# must also be able to select an older version explicitly.
if [ "$(rpm -q --qf '%{NAME}-%{VERSION}-%{RELEASE}.%{ARCH}' outpost)" != "$expected" ]; then
    sudo dnf -y downgrade "$package"
fi
test "$(rpm -q --qf '%{NAME}-%{VERSION}-%{RELEASE}.%{ARCH}' outpost)" = "$expected"
sudo rpm -V --noconfig outpost
for file in /usr/local/bin/outpost-compositor /usr/local/bin/outpost-shell \
    /usr/local/bin/outpost-workspace-launcher /usr/local/sbin/outpost-login-manager \
    /usr/lib/systemd/system/outpost-login-manager.service; do
    test "$(rpm -qf --qf '%{NAME}' "$file")" = outpost
done
test -u /usr/local/bin/outpost-workspace-launcher

# Disposable VM policy only. Product files, PAM and SELinux policy are supplied
# exclusively by the RPM, including default display-manager selection.
sudo install -d /etc/systemd/journald.conf.d
sudo install -m 0644 platform/login-manager/journald-outpost.conf \
    /etc/systemd/journald.conf.d/outpost.conf
sudo systemctl daemon-reload
systemctl is-enabled --quiet outpost-login-manager.service
test "$(systemctl get-default)" = graphical.target
test "$(readlink -f /etc/systemd/system/display-manager.service)" = /usr/lib/systemd/system/outpost-login-manager.service
if systemctl cat gdm.service >/dev/null 2>&1; then
    test "$(systemctl is-enabled gdm.service || true)" = disabled
fi
printf 'Installed and verified RPM: %s\n' "$expected"
