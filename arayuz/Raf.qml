import QtQuick
import org.kde.kirigami.primitives as Primitives

// Destenin oturduğu şerit: arama, süzgeçler, durum ve düğmeler.
Rectangle {
    id: kok
    property alias giris: giris
    property var suzgecler: []
    property string suzgec
    property bool adVeriliyor: false
    property var hedef: null
    property string silinen
    property bool secimVar: false
    property bool dar: width < 1180
    signal suzgecSecildi(string id)
    signal ayarlarIstendi()
    signal duraklatIstendi()
    signal geriAlIstendi()
    signal tus(var olay)
    color: Tema.raf
    Rectangle { width: parent.width; height: 1; color: Tema.cizgi }
    MouseArea { anchors.fill: parent }

    Item {
        anchors.horizontalCenter: parent.horizontalCenter
        width: parent.width - 96; height: parent.height

        Rectangle {
            id: arama
            anchors.verticalCenter: parent.verticalCenter
            width: kok.dar ? 230 : 320; height: 40; radius: 9
            color: Tema.yuzey
            border { width: kok.adVeriliyor ? 2 : 1; color: kok.adVeriliyor ? Tema.vurgu : Tema.cizgi }
            Primitives.Icon {
                x: 12; anchors.verticalCenter: parent.verticalCenter; width: 18; height: 18
                source: kok.adVeriliyor ? "edit-rename" : "edit-find"; isMask: true; color: Tema.soluk
            }
            TextInput {
                id: giris
                x: 40; width: parent.width - 52; height: parent.height
                verticalAlignment: TextInput.AlignVCenter
                font { family: Tema.aile; pixelSize: 16; weight: Font.Medium }
                color: Tema.yazi; selectionColor: Tema.vurgu; selectedTextColor: Tema.murekkep
                clip: true; focus: true; selectByMouse: true
                maximumLength: kok.adVeriliyor ? 60 : 200
                Keys.priority: Keys.BeforeItem
                Keys.onPressed: o => kok.tus(o)
                Accessible.name: ipucu.text
                cursorDelegate: Rectangle {
                    id: imlec
                    width: 2; color: Tema.vurgu; visible: giris.activeFocus
                }
                Yazi { id: ipucu; anchors.fill: parent; verticalAlignment: Text.AlignVCenter; visible: giris.text === "" && giris.preeditText === ""; text: kok.adVeriliyor ? "Kartın adı" : "Yaz, bulsun"; font.pixelSize: 16; color: Tema.soluk }
            }
        }

        Row {
            id: suzgecSirasi
            anchors { left: arama.right; leftMargin: 20; verticalCenter: parent.verticalCenter }
            visible: !kok.adVeriliyor
            Repeater {
                model: kok.suzgecler
                Item {
                    id: s
                    required property var modelData
                    readonly property bool secili: modelData.id === kok.suzgec
                    width: sy.implicitWidth + (kok.dar ? 18 : 24); height: 40
                    Accessible.role: Accessible.RadioButton
                    Accessible.name: modelData.ad
                    Accessible.checked: secili
                    Yazi {
                        id: sy; anchors.centerIn: parent; text: s.modelData.ad; font.weight: s.secili ? Font.Bold : Font.Medium
                        color: s.secili || sf.containsMouse ? Tema.yazi : Tema.soluk
                    }
                    Rectangle { anchors { horizontalCenter: parent.horizontalCenter; bottom: parent.bottom; bottomMargin: 4 } height: 2; radius: 1; width: s.secili ? sy.implicitWidth : 0; color: Tema.vurgu; Behavior on width { NumberAnimation { duration: Tema.sure(150); easing.type: Easing.OutCubic } } }
                    MouseArea { id: sf; anchors.fill: parent; hoverEnabled: true; onClicked: kok.suzgecSecildi(s.modelData.id) }
                }
            }
        }
        Yazi { visible: kok.adVeriliyor; anchors { left: arama.right; leftMargin: 20; verticalCenter: parent.verticalCenter } text: "Enter kaydeder, Esc vazgeçer"; color: Tema.soluk }

        Row {
            anchors { right: parent.right; verticalCenter: parent.verticalCenter }
            spacing: 6
            readonly property real yer: parent.width - arama.width - suzgecSirasi.width - 40
            Row {
                visible: kok.silinen !== ""
                spacing: 4
                Yazi { anchors.verticalCenter: parent.verticalCenter; text: kok.silinen; color: Tema.soluk; rightPadding: 6 }
                Dugme { yazi: "Geri al"; simge: "edit-undo"; dolgun: true; onTiklandi: kok.geriAlIstendi() }
            }
            // Enter'ın ne yapacağı: hedef pencerenin adı ve simgesi
            Row {
                visible: kok.silinen === "" && kok.secimVar && !kok.adVeriliyor && !Arka.duraklat && parent.yer > 330
                height: 36; spacing: 7
                Primitives.Icon { visible: !!kok.hedef?.simge; anchors.verticalCenter: parent.verticalCenter; width: 18; height: 18; source: kok.hedef?.simge ?? "" }
                Yazi { anchors.verticalCenter: parent.verticalCenter; color: Tema.soluk; rightPadding: 8; text: kok.hedef ? kok.hedef.ad + " içine yapışır" : "Panoya konur"; width: Math.min(implicitWidth, 250) }
            }
            Yazi { visible: Arka.duraklat && !kok.dar; anchors.verticalCenter: parent.verticalCenter; text: "Kayıt duraklatıldı"; color: Tema.vurgu; font.weight: Font.DemiBold; rightPadding: 6 }
            Dugme { yazi: Arka.duraklat ? "Sürdür" : ""; kisayol: "Kaydı duraklat"; simge: Arka.duraklat ? "media-playback-start" : "media-playback-pause"; vurgulu: Arka.duraklat; onTiklandi: kok.duraklatIstendi() }
            Dugme { simge: "configure"; kisayol: "Ayarlar"; onTiklandi: kok.ayarlarIstendi() }
        }
    }
}
