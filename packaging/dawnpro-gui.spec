%global debug_package %{nil}

Name:           dawnpro-gui
Version:        2.0.0
Release:        1%{?dist}
Summary:        Native Rust GTK4/Libadwaita GUI for Moondrop Dawn Pro DAC/AMP

License:        MIT
URL:            https://github.com/shaypower/DawnPro-GUI

BuildRequires:  cargo
BuildRequires:  rust
BuildRequires:  gcc
BuildRequires:  pkg-config
BuildRequires:  gtk4-devel
BuildRequires:  libadwaita-devel
BuildRequires:  libusb1-devel

Requires:       gtk4
Requires:       libadwaita
Requires:       libusb1

%description
Native Rust control center for the Moondrop Dawn Pro Dual CS43131 portable
DAC/AMP. Supports hardware volume, output gain, LED behavior, and digital
filter selection.

%prep
# Build directly from local source directory when using rpmbuild --build-in-place

%build
cargo build --release --offline

%install
install -Dm755 target/release/dawnpro-gui %{buildroot}%{_bindir}/dawnpro-gui
install -Dm644 packaging/dawnpro-gui.desktop %{buildroot}%{_datadir}/applications/dawnpro-gui.desktop
install -Dm644 assets/moondrop.png %{buildroot}%{_datadir}/icons/hicolor/256x256/apps/moondrop.png
install -Dm644 packaging/99-dawn-pro.rules %{buildroot}%{_udevrulesdir}/99-dawn-pro.rules
install -Dm644 LICENSE %{buildroot}%{_licensedir}/%{name}/LICENSE

%post
udevadm control --reload-rules >/dev/null 2>&1 || :
udevadm trigger >/dev/null 2>&1 || :

%files
%license LICENSE
%{_bindir}/dawnpro-gui
%{_datadir}/applications/dawnpro-gui.desktop
%{_datadir}/icons/hicolor/256x256/apps/moondrop.png
%{_udevrulesdir}/99-dawn-pro.rules

%changelog
* Fri Dec 11 2026 Open Source Contributors - 2.0.0-1
- Initial Rust (GTK4 + Libadwaita + rusb) package for Fedora
