#!/usr/bin/env bash
# Verifica prerequisiti Linux per build Tauri (GTK/WebKit).
# Fallisce subito con istruzioni apt invece di errori rust-lld oscuri.
set -euo pipefail

if [[ "$(uname -s)" != "Linux" ]]; then
  exit 0
fi

if ! command -v pkg-config >/dev/null 2>&1; then
  echo "✗ manca il comando: pkg-config" >&2
  echo "  sudo apt install -y pkg-config build-essential \\" >&2
  echo "    libwebkit2gtk-4.1-dev libgtk-3-dev \\" >&2
  echo "    libayatana-appindicator3-dev librsvg2-dev \\" >&2
  echo "    libxdo-dev libssl-dev patchelf" >&2
  exit 1
fi

missing=()
for pc in webkit2gtk-4.1 gtk+-3.0; do
  if ! pkg-config --exists "$pc" 2>/dev/null; then
    missing+=("$pc")
  fi
done

if ((${#missing[@]} > 0)); then
  echo "✗ dipendenze di sviluppo Linux mancanti (pkg-config): ${missing[*]}" >&2
  echo "  I pacchetti runtime non bastano: servono i *-dev*." >&2
  echo "  sudo apt install -y \\" >&2
  echo "    libwebkit2gtk-4.1-dev libgtk-3-dev \\" >&2
  echo "    libayatana-appindicator3-dev librsvg2-dev" >&2
  echo >&2
  echo "  Se apt segnala conflitti su libpcre2-* (repo Sury/PHP)," >&2
  echo "  allinea PCRE2 a Debian con --allow-downgrades (vedi README)." >&2
  exit 1
fi

echo "✓ dipendenze Linux GTK/WebKit OK"
