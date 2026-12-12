# DawnPro GUI (Rust)

Native **Rust (GTK 4 + Libadwaita + `rusb`)** desktop application to control the **Moondrop Dawn Pro** (Dual CS43131) portable DAC/AMP on Linux / Fedora, featuring a minimalist dark interface inspired by Apple HIG.

## Features

* **Multi-language UI:** English (default), German (`Deutsch`), and Spanish (`Español`) with instant live switching from the header bar.
* **Hardware Volume Control:** 0–60 steps using the DAC's hardware volume table, dB & percentage readout, mute toggle, and quick presets (25/50/75/100%).
* **Output Gain:** Low (`1.2 Vrms`) and High (`4.0 Vrms`).
* **Front LED Indicator:** On, Temporary, or Off.
* **CS43131 Digital Filters:** Fast/Slow Roll-Off (Low Latency & Phase Compensated) and Non-Oversampling (NOS).
* **Keyboard Shortcuts:** `Ctrl+R` (sync), `Ctrl+S` (save defaults to `~/.config/dawnpro/config.json`), `M`/`Space` (mute), `+`/`-` or arrow keys (volume ±1).
* **Lightweight Native Binary (~1.2 MB):** Embedded CSS and icon, plus `udev` rule for passwordless USB access.

---

## Installation on Fedora

### Option 1: Native `.rpm` Package (Recommended)
Download the `.rpm` from **Releases** and install it with:

```bash
sudo dnf install ./dawnpro-gui-2.0.0-1.fc43.x86_64.rpm
```

*(If your DAC was already plugged in, unplug and replug it once so the `udev` rule takes effect.)*

### Option 2: Build from Source

```bash
sudo dnf install rust cargo gcc pkg-config gtk4-devel libadwaita-devel libusb1-devel
cargo test
cargo build --release
```

Install locally (binary + desktop entry + icon + `udev` rule):
```bash
./packaging/install-local.sh
```

Build your own Fedora `.rpm`:
```bash
sudo dnf install rpm-build
rpmbuild -bb --build-in-place --define "_topdir $PWD/rpmbuild" packaging/dawnpro-gui.spec
```

---

## Acknowledgments & License

Special thanks to **Shay Power** for creating the original Python implementation, [shaypower/DawnPro-GUI](https://github.com/shaypower/DawnPro-GUI). His work and USB protocol implementation were a huge help at the beginning and served as the foundation for building this native Rust version.

Licensed under the **MIT License** — see [LICENSE](LICENSE).
