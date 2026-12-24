import QtQuick
import QtQuick.Effects

// Kartın sağ tık menüsü; klavyeyle de gezilir.
Item {
    id: kok
    property var satirlar: []           // { ad, simge, kisayol, is }
    property int sec: -1
    property bool acik: false
    signal secildi(string is)
    width: 268; height: liste.height + 12
    visible: opacity > 0
    opacity: acik ? 1 : 0
    scale: acik ? 1 : 0.96
    transformOrigin: Item.Bottom
    Behavior on opacity { NumberAnimation { duration: Tema.sure(100) } }
    Behavior on scale { NumberAnimation { duration: Tema.sure(120); easing.type: Easing.OutCubic } }
    function tus(o) {
        const n = satirlar.length
        if (o.key === Qt.Key_Down) sec = (sec + 1) % n
        else if (o.key === Qt.Key_Up) sec = (sec + n - (sec < 0 ? 0 : 1)) % n
        else if ((o.key === Qt.Key_Return || o.key === Qt.Key_Enter) && sec >= 0) secildi(satirlar[sec].is)
        else if (o.key === Qt.Key_Escape || o.key === Qt.Key_Menu) acik = false
        else return
        o.accepted = true
    }
    RectangularShadow { anchors.fill: parent; radius: 12; blur: 26; offset.y: 6; color: "#80080816" }
    Rectangle { anchors.fill: parent; radius: 12; color: Tema.yuzey; border { width: 1; color: Tema.cizgi } }
    MouseArea { anchors.fill: parent }
    Column {
        id: liste
        x: 6; y: 6; width: parent.width - 12
        Repeater {
            model: kok.satirlar
            Dugme {
                required property var modelData
                required property int index
                width: liste.width; yayvan: true
                yazi: modelData.ad; simge: modelData.simge; kisayol: modelData.kisayol ?? ""
                secili: kok.sec === index
                onTiklandi: kok.secildi(modelData.is)
            }
        }
    }
}
