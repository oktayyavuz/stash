#!/usr/bin/env bash
# Stash'i yalnız bu kullanıcıya kurar. Yönetici yetkisi istemez.
#   ./kur.sh              kur
#   ./kur.sh --otomatik   kur ve oturum açılınca başlat
set -euo pipefail
cd "$(dirname "$(realpath "$0")")"

KIMLIK=io.github.oktayyavuz.stash
VERI="${XDG_DATA_HOME:-$HOME/.local/share}"
AYAR="${XDG_CONFIG_HOME:-$HOME/.config}"
KOMUT="$HOME/.local/bin"
OTOMATIK=0
for a in "$@"; do
  case "$a" in
    --otomatik) OTOMATIK=1 ;;
    -h|--yardim|--help) sed -n '2,4p' "$0" | cut -c3-; exit 0 ;;
    *) echo "Bilinmeyen seçenek: $a" >&2; exit 2 ;;
  esac
done

eksik=()
command -v qml6 >/dev/null || eksik+=("qml6 (qt6-declarative)")
[ -x hazir/stash ] || command -v cargo >/dev/null || eksik+=("cargo (Rust)")
QML="$(qtpaths6 --query QT_INSTALL_QML 2>/dev/null || echo /usr/lib/qt6/qml)"
for m in org/kde/layershell org/kde/kirigami org/kde/kirigamiaddons/formcard org/kde/plasma/workspace/dbus; do
  [ -d "$QML/$m" ] || eksik+=("$m")
done
if [ ${#eksik[@]} -gt 0 ]; then
  echo "Kurulamadı, şunlar eksik:" >&2
  printf '  - %s\n' "${eksik[@]}" >&2
  echo "Stash, KDE Plasma 6 (Wayland) için yazıldı: plasma-workspace, layer-shell-qt, kirigami, kirigami-addons." >&2
  exit 1
fi
[ -d "$QML/org/kde/syntaxhighlighting" ] || echo "Not: syntax-highlighting yok; kod kartları renksiz görünecek."

if [ -x hazir/stash ]; then
IKILI=hazir/stash   # yayın paketiyle derlenmiş gelir
else
# Derleme geçici klasörde yapılır, proje klasöründe artık kalmaz.
ONBELLEK="${XDG_CACHE_HOME:-$HOME/.cache}"; mkdir -p "$ONBELLEK"
DERLEME="$(mktemp -d "$ONBELLEK/stash-derleme.XXXXXX")"
trap 'rm -rf "$DERLEME"' EXIT
echo "Derleniyor, bir iki dakika sürebilir..."
(cd yardimci && CARGO_TARGET_DIR="$DERLEME" cargo build --release --locked --quiet)
IKILI="$DERLEME/release/stash"
fi

# Açık bir Stash varsa yeni dosyalarla yeniden başlasın diye kapat. Geçmiş ve ayarlar yerinde durur.
ACIKTI=0
if [ -x "$KOMUT/stash" ] && "$KOMUT/stash" kapat 2>/dev/null; then
  ACIKTI=1
  for _ in $(seq 30); do busctl --user status "$KIMLIK" >/dev/null 2>&1 || break; sleep 0.1; done
fi

rm -rf "$VERI/stash"
mkdir -p "$VERI/stash" "$KOMUT" "$VERI/applications" "$VERI/icons/hicolor/scalable/apps"
cp -r arayuz "$VERI/stash/arayuz"
install -m755 "$IKILI" "$KOMUT/stash"
install -m644 simge/stash.svg "$VERI/icons/hicolor/scalable/apps/stash.svg"

# X-KDE-Wayland-Interfaces: eski Plasma 6 sürümleri yapıştırma tuşu için bu izni arar.
cat > "$VERI/applications/$KIMLIK.desktop" <<D
[Desktop Entry]
Type=Application
Name=Stash
GenericName=Pano geçmişi
Comment=Kopyaladıklarını kart destesi olarak saklar ve yapıştırır
Exec="$KOMUT/stash" ac
Icon=stash
Terminal=false
Categories=Utility;Qt;KDE;
Keywords=pano;kopyala;yapıştır;geçmiş;clipboard;
StartupNotify=false
OnlyShowIn=KDE;
X-KDE-Wayland-Interfaces=org_kde_kwin_fake_input,org_kde_plasma_window_management
Actions=ayarlar;kapat;

[Desktop Action ayarlar]
Name=Ayarlar
Exec="$KOMUT/stash" ayarlar

[Desktop Action kapat]
Name=Kapat
Exec="$KOMUT/stash" kapat
D

# Ayar penceresini qml6 açtığı için kimliği farklıdır; görev çubuğunda doğru ad ve simge çıksın.
cat > "$VERI/applications/$KIMLIK.qml.desktop" <<D
[Desktop Entry]
Type=Application
Name=Stash
Exec="$KOMUT/stash" ayarlar
Icon=stash
NoDisplay=true
D

if [ $OTOMATIK = 1 ]; then
  mkdir -p "$AYAR/autostart"
  sed -e '/^Actions=/,$d' -e 's/" ac$/"/' "$VERI/applications/$KIMLIK.desktop" > "$AYAR/autostart/$KIMLIK.desktop"
fi
command -v kbuildsycoca6 >/dev/null && kbuildsycoca6 >/dev/null 2>&1 || true
# Açık Plasma simge listesini bellekte tutar; haber verilmezse yeni logo boş sayfa görünür.
command -v dbus-send >/dev/null && dbus-send --session --type=signal /KIconLoader org.kde.KIconLoader.iconChanged int32:0 2>/dev/null || true

echo "Stash kuruldu. Başlatmak için: $KOMUT/stash   Desteyi açmak için: Meta+Shift+V"
[ $OTOMATIK = 1 ] && echo "Oturum açılınca kendiliğinden başlayacak."
if [ $ACIKTI = 1 ]; then
  setsid -f "$KOMUT/stash" >/dev/null 2>&1 </dev/null
  echo "Açık olan Stash yeni sürümüyle yeniden açıldı."
fi
exit 0
