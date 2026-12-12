#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"
BIN="$PROJECT_DIR/target/release/dawnpro-gui"

if [[ ! -x "$BIN" ]]; then
    echo "Compilando en modo release..."
    (cd "$PROJECT_DIR" && cargo build --release)
fi

echo "Instalando dawnpro-gui en el sistema (requiere sudo)..."
sudo install -Dm755 "$BIN" /usr/local/bin/dawnpro-gui
sudo install -Dm644 "$SCRIPT_DIR/dawnpro-gui.desktop" /usr/share/applications/dawnpro-gui.desktop
sudo install -Dm644 "$PROJECT_DIR/assets/moondrop.png" /usr/share/icons/hicolor/256x256/apps/moondrop.png
sudo install -Dm644 "$SCRIPT_DIR/99-dawn-pro.rules" /etc/udev/rules.d/99-dawn-pro.rules

sudo udevadm control --reload-rules
sudo udevadm trigger
sudo update-desktop-database /usr/share/applications 2>/dev/null || true
sudo gtk-update-icon-cache -f /usr/share/icons/hicolor 2>/dev/null || true

echo "Listo. Ya puedes abrir 'DawnPro GUI' desde el menú de aplicaciones o ejecutar 'dawnpro-gui'."
