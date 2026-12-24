import QtQuick
import QtQuick.Window
import org.kde.layershell as Layer
import "."

/* Destenin penceresi yalnız açıkken vardır; kapalıyken hiçbir şey çizilmez.
   Pencere bütün ekranı kaplar ki kartların dışına tıklayınca kapansın. */
QtObject {
    id: kok
    property bool klavye: false
    property bool bekleniyor: false

    function ac(hedef) {
        if (bekleniyor || yenidenAc.running) return
        if (pencere.visible && deste.acik && !isiniyor) { deste.kapan(); klavye = false; return }
        bekleniyor = true
        Arka.iste({ k: "liste" }, y => {
            bekleniyor = false
            if (!y) return
            ayarAl(y.ayar)
            bilgi.visible = false
            isinma.stop()
            isiniyor = false
            gelen = () => { klavye = true; pencere.visible = true; deste.ac(y.kartlar, hedef) }
            // Klavye odağı yalnız pencere açılırken verilir; ısınan ya da kapanmakta olan pencereyi baştan aç.
            if (pencere.visible) { deste.birak(); pencere.visible = false; yenidenAc.start() }
            else gelen()
        })
    }
    property var gelen
    property var yenidenAcan: Timer { id: yenidenAc; interval: 30; onTriggered: kok.gelen() }
    function ayarAl(a) { Arka.azHareket = a.az_hareket; Arka.duraklat = a.duraklat }
    // Klavyeyi hemen bırak: odak, deste daha kapanırken eski pencereye döner.
    function kapan() { klavye = false; deste.kapan() }

    property var dinleyici: Connections {
        target: Arka
        function onOlay(o) {
            if (o.o === "ac") kok.ac(o.hedef)
            else if (o.o === "degisti") { if (deste.acik && !kok.isiniyor) Arka.iste({ k: "liste" }, y => { if (y && deste.acik && !kok.isiniyor) { kok.ayarAl(y.ayar); deste.yenile(y.kartlar) } }) }
            else if (o.o === "bilgi") bilgi.goster(o.tur)
        }
    }
    Component.onCompleted: Arka.iste({ k: "hazir" }, y => { if (y?.ac) ac(y.hedef); else isinma.start() })

    // İlk açılış da takılmasın: pencere bir kez ekranın dışında, boş olarak çizilir.
    property bool isiniyor: false
    property var isinmaBasi: Timer { id: isinma; interval: 1500; onTriggered: if (!pencere.visible) { kok.isiniyor = true; pencere.visible = true; deste.isin(); isinmaSonu.start() } }
    property var isinmaBitis: Timer { id: isinmaSonu; interval: 700; onTriggered: if (kok.isiniyor) deste.kapan() }

    property Window destePenceresi: Window {
        id: pencere
        visible: false
        color: "transparent"
        title: "Stash"
        flags: Qt.FramelessWindowHint
        width: Screen.width; height: Screen.height
        Layer.Window.scope: "stash"
        Layer.Window.layer: Layer.Window.LayerOverlay
        Layer.Window.anchors: Layer.Window.AnchorLeft | Layer.Window.AnchorRight | Layer.Window.AnchorBottom
        // Sürüklerken pencere aşağı çekilir ki alttaki pencerelere bırakılabilsin.
        Layer.Window.margins.bottom: kok.isiniyor ? -height - 40 : deste.surukleniyor ? 8 - height : 0
        Layer.Window.exclusionZone: -1
        Layer.Window.keyboardInteractivity: kok.klavye ? Layer.Window.KeyboardInteractivityExclusive : Layer.Window.KeyboardInteractivityNone
        Deste {
            id: deste
            anchors.fill: parent
            onKapanIstendi: kok.kapan()
            onKapandi: { pencere.visible = false; kok.isiniyor = false; tumu = []; kartlar = []; Arka.iste({ k: "kapandi" }) }
            onYapistirIstendi: (id, duz) => { kok.klavye = false; Arka.iste({ k: "yapistir", id: id, duz: duz }) }
            onPanoIstendi: (id, duz) => { kok.klavye = false; Arka.iste({ k: "pano", id: id, duz: duz }) }
            onSuruklemeBasladi: kok.klavye = false
        }
    }

    // Kendiliğinden yapıştırılamadığında ya da yalnız panoya konduğunda kısa bilgi
    property Window bilgiPenceresi: Window {
        id: bilgi
        function goster(tur) { yazi.text = tur === "pano" ? "Panoya kondu" : "Panoda, Ctrl+V ile yapıştır"; visible = true; bilgiSuresi.restart() }
        visible: false
        color: "transparent"
        title: "Stash"
        flags: Qt.FramelessWindowHint | Qt.WindowTransparentForInput | Qt.WindowDoesNotAcceptFocus
        width: yazi.implicitWidth + 44; height: 46
        Layer.Window.scope: "stash-bilgi"
        Layer.Window.layer: Layer.Window.LayerOverlay
        Layer.Window.anchors: Layer.Window.AnchorBottom
        Layer.Window.margins.bottom: 28
        Layer.Window.keyboardInteractivity: Layer.Window.KeyboardInteractivityNone
        Rectangle { anchors.fill: parent; radius: 10; color: Tema.raf; border { width: 1; color: Tema.cizgi } }
        Yazi { id: yazi; anchors.centerIn: parent; font.pixelSize: 15; font.weight: Font.DemiBold }
        Timer { id: bilgiSuresi; interval: 2200; onTriggered: bilgi.visible = false }
    }
}
