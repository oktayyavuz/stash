import QtQuick
import QtQuick.Effects
import org.kde.kirigami.primitives as Primitives
import "mantik.js" as M

// Tek kart: içeriği neyse odur. Resim kartı resmin, renk kartı rengin kendisidir.
Item {
    id: kok
    required property var kart
    property bool secili: false
    property int numara: 0              // 1-9: hızlı seçim
    property double simdi: Date.now()
    property real golge: 1

    readonly property string tur: kart?.tur ?? ""
    readonly property bool resimli: !!kart?.kucuk
    readonly property bool bozuk: (kart?.bozuk ?? false) || resim.item?.status === Image.Error
    readonly property color zemin: tur === "renk" ? Qt.rgba(kart.renk[0] / 255, kart.renk[1] / 255, kart.renk[2] / 255, 1)
        : tur === "kod" || tur === "resim" || resimli ? Tema.kodZemin : Tema.kagit
    readonly property bool acik: tur === "renk" ? M.acikMi(kart.renk) : zemin === Tema.kagit
    readonly property color yaziRengi: acik ? Tema.kagitYazi : Tema.yazi
    readonly property color solukRengi: tur === "renk" ? yaziRengi : acik ? Tema.kagitSoluk : Tema.soluk
    readonly property int kose: 12

    RectangularShadow {
        anchors.fill: parent
        offset.y: 6; blur: 22; radius: kok.kose
        color: Qt.rgba(0.03, 0.03, 0.09, 0.42 * kok.golge)
    }
    Rectangle {
        anchors.fill: parent
        radius: kok.kose
        color: kok.zemin
        antialiasing: true
        // Üst üste binen açık kartlar birbirinden ayrılsın
        border.width: 1
        border.color: kok.acik ? Qt.rgba(0.1, 0.1, 0.2, 0.16) : Qt.rgba(1, 1, 1, 0.1)
    }

    Loader {
        id: resim
        anchors.fill: parent
        active: kok.resimli && !(kok.kart?.bozuk ?? false)
        sourceComponent: Primitives.ShadowedImage {
            source: kok.kart?.kucuk ?? ""
            radius: kok.kose
            fillMode: Image.PreserveAspectCrop
            asynchronous: true
            color: Tema.kodZemin
            antialiasing: true
        }
    }

    // --- Başlık: geldiği uygulama, ad ya da tür, numara -------------------------------------
    Rectangle {
        // Resmin üstünde başlık okunsun
        visible: kok.resimli
        x: 8; y: 8; height: 28; radius: 7
        width: baslik.width + 18
        color: Tema.raf
    }
    Row {
        id: baslik
        x: kok.resimli ? 13 : 12; y: 8; height: 28; spacing: 7
        Rectangle {
            anchors.verticalCenter: parent.verticalCenter
            visible: width > 0
            width: kok.numara > 0 ? 22 : 0; height: 22; radius: 6; clip: true
            Behavior on width { NumberAnimation { duration: Tema.sure(130); easing.type: Easing.OutCubic } }
            color: "transparent"
            border { width: 1; color: Qt.alpha(baslik.renk, 0.45) }
            Yazi { anchors.centerIn: parent; text: kok.numara || ""; font.pixelSize: 13; font.weight: Font.DemiBold; color: baslik.renk }
        }
        readonly property color renk: kok.resimli ? Tema.yazi : kok.solukRengi
        Primitives.Icon {
            anchors.verticalCenter: parent.verticalCenter
            width: 18; height: 18
            visible: !!kok.kart?.uyg?.simge
            source: kok.kart?.uyg?.simge ?? ""
        }
        Yazi {
            anchors.verticalCenter: parent.verticalCenter
            width: Math.min(implicitWidth, kok.width - 26 - (kok.numara ? 29 : 0) - (kok.kart?.uyg?.simge ? 25 : 0) - (kok.kart?.igne ? 29 : 0))
            text: kok.kart ? kok.kart.ad || M.turAdi(kok.kart) : ""
            font.pixelSize: 13; font.weight: kok.kart?.ad ? Font.Bold : Font.DemiBold
            color: kok.kart?.ad && !kok.resimli ? kok.yaziRengi : baslik.renk
        }
        Rectangle {
            anchors.verticalCenter: parent.verticalCenter
            visible: !!kok.kart?.igne
            width: 22; height: 22; radius: 6
            color: Tema.vurgu
            Primitives.Icon { anchors.centerIn: parent; width: 16; height: 16; source: "pin"; isMask: true; color: Tema.murekkep }
        }
    }

    // --- Gövde ------------------------------------------------------------------------------
    Loader {
        id: govde
        x: 14; y: 44
        width: kok.width - 40; height: kok.height - 44 - 40
        sourceComponent: !kok.kart ? null : kok.bozuk ? cBozuk : kok.resimli ? null
            : ({ yazi: cYazi, baglanti: cBaglanti, kod: cKod, renk: cRenk, dosya: cDosya })[kok.tur] ?? null
    }
    Component {
        id: cYazi
        Yazi {
            text: kok.kart?.ozet ?? ""
            color: kok.yaziRengi
            readonly property int punto: M.yaziBoyu(text)
            font.pixelSize: punto
            font.weight: punto > 15 ? Font.DemiBold : Font.Medium
            lineHeight: punto > 15 ? 1.18 : 1.3
            wrapMode: Text.Wrap
            clip: true
        }
    }
    Component {
        id: cBaglanti
        Item {
            clip: true
            Yazi {
                id: alan
                width: parent.width
                text: kok.kart?.alan ?? ""
                color: kok.yaziRengi
                font.pixelSize: (kok.kart?.alan ?? "").length > 18 ? 17 : 21; font.weight: Font.Bold
                wrapMode: Text.WrapAnywhere; maximumLineCount: 3
            }
            Yazi {
                anchors { top: alan.bottom; topMargin: 8; bottom: parent.bottom }
                width: parent.width
                text: kok.kart?.yol ?? ""
                color: kok.solukRengi
                lineHeight: 1.25
                wrapMode: Text.WrapAnywhere
            }
        }
    }
    Component {
        id: cKod
        Item {
            clip: true
            Loader {
                id: renkli
                source: "KodYazi.qml"
                readonly property bool kisa: (kok.kart?.satir ?? 9) < 4
                width: kisa ? parent.width : 600
                Binding { target: renkli.item; property: "wrapMode"; value: renkli.kisa ? TextEdit.WrapAtWordBoundaryOrAnywhere : TextEdit.NoWrap; when: renkli.status === Loader.Ready }
                Binding { target: renkli.item; property: "font.pixelSize"; value: renkli.kisa ? 15 : 13; when: renkli.status === Loader.Ready }
                Binding { target: renkli.item; property: "text"; value: kok.kart?.ozet ?? ""; when: renkli.status === Loader.Ready }
                Binding { target: renkli.item; property: "dil"; value: kok.kart?.dil ?? ""; when: renkli.status === Loader.Ready }
            }
            Yazi {
                visible: renkli.status === Loader.Error
                text: kok.kart?.ozet ?? ""
                font.family: Tema.esAralik; font.pixelSize: 13
            }
        }
    }
    Component {
        id: cRenk
        Column {
            spacing: 6
            Yazi { text: kok.kart?.renk ? M.onalti(kok.kart.renk) : ""; color: kok.yaziRengi; font.pixelSize: text.length > 7 ? 21 : 25; font.weight: Font.Bold }
            Yazi { width: parent.width; text: kok.kart?.renk ? M.rgbYaz(kok.kart.renk) : ""; color: kok.yaziRengi; wrapMode: Text.Wrap }
        }
    }
    Component {
        id: cDosya
        Item {
            readonly property var dosyalar: kok.kart?.dosyalar ?? []
            clip: true
            // Tek dosya: büyük simge
            Column {
                visible: parent.dosyalar.length === 1
                width: parent.width; spacing: 12
                Primitives.Icon { width: 72; height: 72; source: visible ? kok.kart?.dosyalar[0]?.simge ?? "" : ""; fallback: "unknown" }
                Yazi {
                    width: parent.width
                    text: kok.kart?.dosyalar?.[0]?.ad ?? ""
                    color: kok.yaziRengi; font.pixelSize: 16; font.weight: Font.DemiBold
                    wrapMode: Text.WrapAnywhere; maximumLineCount: 3
                }
            }
            Column {
                visible: parent.dosyalar.length > 1
                width: parent.width; spacing: 3
                Repeater {
                    model: kok.kart?.dosyalar?.length > 1 ? kok.kart.dosyalar.slice(0, 4) : []
                    Row {
                        required property var modelData
                        spacing: 8
                        Primitives.Icon { width: 32; height: 32; source: modelData.simge; fallback: "unknown" }
                        Yazi { anchors.verticalCenter: parent.verticalCenter; width: kok.width - 84; text: modelData.ad; color: kok.yaziRengi; elide: Text.ElideMiddle }
                    }
                }
                Yazi { visible: (kok.kart?.dosyaSayisi ?? 0) > 4; topPadding: 3; text: "ve " + M.sayi((kok.kart?.dosyaSayisi ?? 0) - 4) + " dosya daha"; color: kok.solukRengi }
            }
        }
    }
    Component {
        id: cBozuk
        Column {
            spacing: 10; topPadding: 10
            Primitives.Icon { width: 48; height: 48; source: "image-missing"; isMask: true; color: Tema.soluk }
            Yazi { width: parent.width; text: "Resim açılamadı"; font.pixelSize: 17; font.weight: Font.DemiBold; wrapMode: Text.Wrap }
            Yazi { width: parent.width; text: "Yapıştırınca olduğu gibi gider."; color: Tema.soluk; wrapMode: Text.Wrap }
        }
    }

    // --- Alt bilgi: kart rafın arkasından çıkınca görünür -------------------------------------
    Rectangle {
        visible: kok.resimli
        anchors { left: parent.left; bottom: parent.bottom; margins: 8 }
        height: 26; radius: 7; width: alt.implicitWidth + 18
        color: Tema.raf
    }
    Yazi {
        id: alt
        x: kok.resimli ? 17 : 14
        anchors { bottom: parent.bottom; bottomMargin: 12 }
        width: Math.min(implicitWidth, kok.width - 28)
        text: kok.kart ? M.bilgi(kok.kart, kok.simdi) : ""
        font.pixelSize: 13
        color: kok.resimli ? Tema.yazi : kok.solukRengi
    }

    Rectangle {
        anchors { fill: parent; margins: -3 }
        radius: kok.kose + 3
        color: "transparent"
        border { width: 3; color: Tema.vurgu }
        antialiasing: true
        opacity: kok.secili ? 1 : 0
        visible: opacity > 0
        Behavior on opacity { NumberAnimation { duration: Tema.sure(110) } }
    }
}
