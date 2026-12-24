#!/usr/bin/env bash
# Stash'i kaldırır. Kopyalama geçmişini ve ayarları da silmek için: ./kaldir.sh --hepsi
set -euo pipefail
KIMLIK=io.github.oktayyavuz.stash
VERI="${XDG_DATA_HOME:-$HOME/.local/share}"
AYAR="${XDG_CONFIG_HOME:-$HOME/.config}"
DURUM="${XDG_STATE_HOME:-$HOME/.local/state}/stash"
KOMUT="$HOME/.local/bin"
case "${1:-}" in ""|--hepsi) ;; *) echo "Bilinmeyen seçenek: $1" >&2; exit 2 ;; esac

if [ -x "$KOMUT/stash" ]; then "$KOMUT/stash" kapat 2>/dev/null && sleep 0.6 || true; fi
# Kısayol Sistem Ayarları'nda artık kalmasın
busctl --user call org.kde.kglobalaccel /kglobalaccel org.kde.KGlobalAccel unregister ss "$KIMLIK" ac >/dev/null 2>&1 || true
rm -rf "$VERI/stash"
rm -f "$KOMUT/stash" "$VERI/applications/$KIMLIK.desktop" "$VERI/applications/$KIMLIK.qml.desktop" "$AYAR/autostart/$KIMLIK.desktop" \
      "$VERI/icons/hicolor/scalable/apps/stash.svg"
[ -z "${XDG_RUNTIME_DIR:-}" ] || rm -rf "$XDG_RUNTIME_DIR/stash"
if [ "${1:-}" = "--hepsi" ]; then rm -rf "$DURUM"; rm -f "$AYAR/stash.json"; fi
command -v kbuildsycoca6 >/dev/null && kbuildsycoca6 >/dev/null 2>&1 || true
echo "Stash kaldırıldı."
[ ! -d "$DURUM" ] || echo "Kopyalama geçmişin duruyor: $DURUM   Silmek için: ./kaldir.sh --hepsi"
