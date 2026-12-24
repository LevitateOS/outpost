%global debug_package %{nil}
Name:           outpost
Version:        0.1.0
Release:        %{?outpost_release}%{!?outpost_release:0.1}%{?dist}
Summary:        Outpost native Wayland desktop and bundled applications
# No project-wide license grant exists in this checkout. This field does not
# grant redistribution rights; individual asset/vendor licenses remain intact.
License:        LicenseRef-Unspecified
URL:            https://github.com/gmkurtzer/outpost
Source0:        outpost-%{version}.tar.gz
BuildRequires:  gcc make cargo >= 1.88 rust >= 1.88
BuildRequires:  pkgconf-pkg-config gtk4-devel libdrm-devel pam-devel
BuildRequires:  libinput-devel libseat-devel libxkbcommon-devel pixman-devel
BuildRequires:  systemd-devel wayland-devel
Requires:       systemd shadow-utils pam selinux-policy-devel policycoreutils-python-utils
Requires:       NetworkManager nftables wireplumber xdg-desktop-portal xdg-desktop-portal-gtk
Requires:       ptyxis firefox nautilus hicolor-icon-theme
Requires(pre):  shadow-utils
Requires(post): systemd policycoreutils-python-utils selinux-policy-devel make
Requires(preun): systemd
Requires(postun): systemd

%description
The complete Outpost session: login manager, compositor, workspace isolation,
native shell, editor, minesweeper, pinball and solitaire. Services are installed
but not automatically enabled or selected as the machine's display manager.

%prep
%setup -q

%build
export CARGO_TARGET_DIR="$PWD/target"
export CARGO_BUILD_JOBS="%{_smp_build_ncpus}"
while IFS= read -r manifest; do
    cargo build --release --frozen --manifest-path "$manifest"
done < tools/rpm/manifests

%install
export CARGO_TARGET_DIR="$PWD/target"
DESTDIR="%{buildroot}" sh tools/rpm/install.sh

%check
# Verify packaging inputs, not hardware-dependent desktop sessions.
sh tests/check-rpm.sh --source

%pre
getent group outpost-greeter >/dev/null || groupadd -r outpost-greeter
getent passwd outpost-greeter >/dev/null || useradd -r -g outpost-greeter -G video,render,input -d /var/lib/outpost-greeter -s /usr/sbin/nologin outpost-greeter

%post
systemctl daemon-reload >/dev/null 2>&1 || :
sh /usr/share/outpost/selinux/install-contexts.sh

%preun
if [ "$1" -eq 0 ]; then
    systemctl disable --now outpost-login-manager.service >/dev/null 2>&1 || :
fi

%postun
systemctl daemon-reload >/dev/null 2>&1 || :
# Keep administrator configuration, account and SELinux policy on removal;
# removing a policy while a session still owns labeled resources is unsafe.

%files
%doc packaging/README.md design/solar/CREDITS.md
/usr/local/bin/outpost-*
/usr/local/sbin/outpost-*
/usr/libexec/outpost-example-extension
/usr/libexec/outpost/
/usr/share/outpost/
/usr/share/applications/org.resf.Outpost.*.desktop
/usr/share/icons/hicolor/scalable/apps/outpost-*.svg
/usr/share/wayland-sessions/outpost.desktop
/usr/share/xdg-desktop-portal/outpost-portals.conf
/usr/lib/systemd/system/outpost-login-manager.service
%dir /etc/outpost
%config(noreplace) /etc/outpost/login-manager.conf
%config(noreplace) /etc/pam.d/outpost
%config(noreplace) /etc/pam.d/outpost-smartcard
%config(noreplace) /etc/pam.d/outpost-greeter
%dir /var/lib/outpost
%attr(0750,outpost-greeter,outpost-greeter) %dir /var/lib/outpost-greeter
