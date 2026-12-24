import QtQuick
import org.kde.kirigami.primitives as Primitives

// Raftaki ve menüdeki küçük düğme: simge, yazı ya da ikisi.
Item {
    id: kok
    property string simge
    property string yazi
    property string kisayol
    property bool secili: false         // klavyeyle üstünde
    property bool vurgulu: false
    property bool yayvan: false         // menü satırı: soldan hizalı
    property bool dolgun: false         // hep zeminli
    signal tiklandi()
    height: 36
    implicitWidth: icerik.implicitWidth + (yazi ? 24 : 18)
    Accessible.role: Accessible.Button
    Accessible.name: yazi || kisayol
    Accessible.onPressAction: tiklandi()
    Rectangle {
        anchors.fill: parent; radius: 8
        color: kok.vurgulu ? Tema.vurgu : fare.pressed ? Tema.cizgi : fare.containsMouse || kok.secili ? Tema.yuzeyUst : kok.dolgun ? Tema.yuzey : "transparent"
        border { width: kok.secili ? 2 : 0; color: Tema.vurgu }
    }
    Row {
        id: icerik
        x: kok.yayvan ? 10 : (kok.width - width) / 2
        height: parent.height; spacing: 8
        Primitives.Icon {
            visible: kok.simge !== ""
            anchors.verticalCenter: parent.verticalCenter
            width: 18; height: 18; source: kok.simge; isMask: true
            color: kok.vurgulu ? Tema.murekkep : Tema.yazi
        }
        Yazi { visible: text !== ""; anchors.verticalCenter: parent.verticalCenter; text: kok.yazi; color: kok.vurgulu ? Tema.murekkep : Tema.yazi; font.weight: Font.DemiBold }
    }
    Yazi { visible: kok.yayvan; anchors { right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter } text: kok.kisayol; font.pixelSize: 13; color: Tema.soluk }
    MouseArea { id: fare; anchors.fill: parent; hoverEnabled: true; onClicked: kok.tiklandi() }
}
