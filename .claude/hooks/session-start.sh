#!/bin/bash
# SessionStart-Hook: installiert die System-Bibliotheken, die der
# amigo-engine-Build benötigt (winit/wgpu/alsa/udev/xkbcommon).
# Ohne sie scheitert `cargo build` an Build-Scripts (libudev-sys, alsa-sys)
# bzw. die Binary panickt beim Start (libxkbcommon-x11).
#
# Idempotent: prüft erst, ob alles vorhanden ist, und installiert nur bei Bedarf.
set -euo pipefail

# Nur in der Remote-Umgebung (Claude Code on the web) laufen lassen.
if [ "${CLAUDE_CODE_REMOTE:-}" != "true" ]; then
  exit 0
fi

need_install=0
command -v pkg-config >/dev/null 2>&1 || need_install=1
pkg-config --exists libudev 2>/dev/null || need_install=1
pkg-config --exists alsa 2>/dev/null || need_install=1
# libxkbcommon-x11 wird zur Laufzeit per dlopen geladen – .so muss vorhanden sein.
ldconfig -p 2>/dev/null | grep -q "libxkbcommon-x11.so.0" || need_install=1

if [ "$need_install" -eq 0 ]; then
  echo "session-start: System-Libs bereits vorhanden – nichts zu tun."
  exit 0
fi

echo "session-start: Installiere System-Libs für den amigo-engine-Build..."
sudo apt-get update -qq
sudo DEBIAN_FRONTEND=noninteractive apt-get install -y \
  pkg-config \
  libudev-dev \
  libasound2-dev \
  libxkbcommon-x11-0

echo "session-start: System-Libs installiert."
