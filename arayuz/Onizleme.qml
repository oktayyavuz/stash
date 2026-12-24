import QtQuick
import QtQuick.Effects
import org.kde.kirigami.primitives as Primitives
import "mantik.js" as M

// Kartın büyük hali: kart destedeki yerinden büyüyerek açılır.
Item {
    id: kok
    property var kart: null
    property var icerik: null
    property bool acik: false
    property rect kaynak                 // kartın destedeki yeri
    property real t: acik ? 1 : 0
    readonly property bool resimMi: !!kart?.kucuk && !kart.bozuk
    readonly property bool koyu: kart?.tur === "kod" || resimMi || !!kart?.bozuk
    visible: t > 0
    Behavior on t { NumberAnimation { duration: Tema.sure(210); easing.type: Easing.OutCubic } }

    readonly property real metinG: Math.min(width - 120, kart?.tur === "kod" ? Math.max(380, Math.min(960, metin.item?.implicitWidth ?? 0)) : kart?.tur === "yazi" && kart.harf < 160 ? 460 : 700)

    // Resim kendi oranında, yazı rahat okunacak genişlikte
    readonly property size boy: {
        const enG = width - 80, enY = height - 48
        if (resimMi) {
            const o = Math.min(enG / kart.g, (enY - 44) / kart.y, Math.max(1, 420 / Math.max(kart.g, kart.y)))
            return Qt.size(Math.max(260, kart.g * o), kart.y * o + 44)
        }
        if (kart?.tur === "renk") return Qt.size(460, 320)
        const g = metinG + 40
        const satir = kart?.tur === "dosya" ? Math.min(40, kart.dosyaSayisi) * 48 + 90 : 0
        const y = satir || Math.max(130, (metin.item?.implicitHeight ?? 0) + 76)
        return Qt.size(g, Math.min(enY, y))
    }
    function kaydir(y) { if (akis.visible) akis.contentY = M.sinirla(akis.contentY + y, 0, Math.max(0, akis.contentHeight - akis.height)) }
    onKartChanged: { icerik = null; akis.contentY = 0; if (kart) Arka.iste({ k: "icerik", id: kart.id }, i => { if (i && kok.kart?.id === i.id) kok.icerik = i }) }

    Item {
        id: govde
        x: M.ara(kok.kaynak.x, (kok.width - kok.boy.width) / 2, kok.t)
        y: M.ara(kok.kaynak.y, kok.height - 24 - kok.boy.height, kok.t)
        width: M.ara(kok.kaynak.width, kok.boy.width, kok.t)
        height: M.ara(kok.kaynak.height, kok.boy.height, kok.t)
        opacity: Math.min(1, kok.t * 3)
        RectangularShadow { anchors.fill: parent; radius: 14; blur: 40; offset.y: 10; color: "#99080816" }
        Rectangle {
            anchors.fill: parent; radius: 14; antialiasing: true
            color: kok.kart?.tur === "renk" ? Qt.rgba(kok.kart.renk[0] / 255, kok.kart.renk[1] / 255, kok.kart.renk[2] / 255, 1) : kok.koyu ? Tema.kodZemin : Tema.kagit
            border { width: 1; color: kok.koyu ? Tema.cizgi : Qt.rgba(0.1, 0.1, 0.2, 0.16) }
        }
        MouseArea { anchors.fill: parent; onWheel: w => kok.kaydir(-w.angleDelta.y) }

        // Resim büyürken de görünür; önce karttaki küçük hali, hazır olunca aslı
        Item {
            visible: kok.resimMi
            anchors { fill: parent; topMargin: 44 * kok.t; margins: 1 }
            Image { anchors.fill: parent; visible: buyuk.status !== Image.Ready; source: kok.resimMi ? kok.kart.kucuk : ""; fillMode: Image.PreserveAspectFit }
            Image {
                id: buyuk
                anchors.fill: parent
                source: kok.acik && kok.resimMi ? kok.kart.resim ?? "" : ""
                sourceSize: Qt.size(Math.round(kok.width * Screen.devicePixelRatio), Math.round(kok.height * Screen.devicePixelRatio))
                asynchronous: true; cache: false
                fillMode: Image.PreserveAspectFit
            }
        }
        Item {
            id: ic
            readonly property color yazi: kok.kart?.tur === "renk" ? (M.acikMi(kok.kart.renk) ? Tema.kagitYazi : Tema.yazi) : kok.koyu ? Tema.yazi : Tema.kagitYazi
            readonly property color soluk: kok.kart?.tur === "renk" ? yazi : kok.koyu ? Tema.soluk : Tema.kagitSoluk
            anchors.fill: parent
            opacity: Math.max(0, (kok.t - 0.45) / 0.55)
            clip: true

            Row {
                x: 20; y: 0; height: 44; spacing: 9
                Primitives.Icon { anchors.verticalCenter: parent.verticalCenter; width: 20; height: 20; visible: !!kok.kart?.uyg?.simge; source: kok.kart?.uyg?.simge ?? "" }
                Yazi { anchors.verticalCenter: parent.verticalCenter; text: kok.kart ? kok.kart.ad || M.turAdi(kok.kart) : ""; font.weight: Font.Bold; color: ic.yazi }
                Yazi { anchors.verticalCenter: parent.verticalCenter; text: kok.kart ? M.bilgi(kok.kart, Date.now()) + (kok.kart.tur === "resim" ? " · " + M.boyut(kok.kart.boyut) : "") : ""; color: ic.soluk; font.pixelSize: 13 }
            }

            // Yazı ve kod
            Flickable {
                id: akis
                visible: !kok.resimMi && kok.kart?.tur !== "renk" && kok.kart?.tur !== "dosya"
                anchors { fill: parent; topMargin: 48; leftMargin: 20; rightMargin: 20; bottomMargin: 16 }
                contentWidth: metin.item?.width ?? 0
                contentHeight: (metin.item?.implicitHeight ?? 0) + kesik.height
                clip: true
                Loader {
                    id: metin
                    active: akis.visible
                    sourceComponent: kok.kart?.tur === "kod" ? cKod : cMetin
                }
                Yazi { id: kesik; y: metin.item?.implicitHeight ?? 0; visible: !!kok.icerik?.kesik; height: visible ? 40 : 0; verticalAlignment: Text.AlignBottom; color: ic.soluk; text: "Önizleme burada kesildi, yapıştırınca hepsi gider." }
            }
            Component {
                id: cMetin
                Yazi {
                    width: kok.metinG
                    text: kok.icerik?.metin ?? kok.kart?.ozet ?? ""
                    color: ic.yazi; font.pixelSize: 16; lineHeight: 1.4
                    wrapMode: Text.Wrap; elide: Text.ElideNone
                }
            }
            Component {
                id: cKod
                KodYazi {
                    width: Math.max(kok.metinG, implicitWidth)
                    text: kok.icerik?.metin ?? kok.kart?.ozet ?? ""
                    // Çok uzun kodda renklendirme arayüzü bekletir
                    dil: (kok.icerik?.metin.length ?? 0) < 60000 ? kok.kart?.dil ?? "" : ""
                    font.pixelSize: 14
                }
            }
            Rectangle {
                visible: akis.visible && akis.contentHeight > akis.height
                anchors { right: parent.right; rightMargin: 6 }
                y: 48 + akis.visibleArea.yPosition * akis.height
                width: 4; radius: 2; height: Math.max(30, akis.visibleArea.heightRatio * akis.height); color: ic.soluk; opacity: 0.6
            }
            // Renk
            Column {
                visible: kok.kart?.tur === "renk"
                x: 20; y: 60; spacing: 10
                readonly property var r: kok.kart?.renk ?? [0, 0, 0, 255]
                Yazi { text: M.onalti(parent.r); font.pixelSize: 44; font.weight: Font.Bold; color: ic.yazi }
                Yazi { text: M.rgbYaz(parent.r); font.pixelSize: 17; color: ic.yazi }
                Yazi { text: M.hslYaz(parent.r); font.pixelSize: 17; color: ic.yazi }
            }
            // Dosyalar
            ListView {
                visible: kok.kart?.tur === "dosya" && !kok.resimMi
                anchors { fill: parent; topMargin: 50; leftMargin: 20; rightMargin: 20; bottomMargin: 12 }
                clip: true
                model: visible ? kok.icerik?.dosyalar ?? [] : []
                delegate: Item {
                    required property var modelData
                    width: ListView.view.width; height: 48
                    Primitives.Icon { y: 6; width: 32; height: 32; source: modelData.simge; fallback: "unknown" }
                    Yazi { x: 44; y: 5; width: parent.width - 150; text: modelData.ad; color: ic.yazi; font.weight: Font.DemiBold; elide: Text.ElideMiddle }
                    Yazi { x: 44; y: 24; width: parent.width - 150; text: modelData.klasor; color: ic.soluk; font.pixelSize: 13; elide: Text.ElideLeft }
                    Yazi { anchors { right: parent.right; verticalCenter: parent.verticalCenter } color: ic.soluk; font.pixelSize: 13; text: modelData.var ? (modelData.simge === "folder" ? "" : M.boyut(modelData.boyut)) : "artık yerinde değil" }
                }
            }
        }
    }
}
