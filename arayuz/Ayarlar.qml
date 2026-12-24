import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.kde.kirigamiaddons.formcard as FormCard
import "mantik.js" as M

// Ayar penceresi: ayrı bir süreçtir, kapanınca belleği de gider. Görünüşü Plasma'nın kendi renkleridir.
Kirigami.ApplicationWindow {
    id: kok
    // Pencerenin uygulama kimliği bundan türer; görev çubuğunda Stash'in adı ve simgesi çıkar.
    readonly property string alan: Qt.application.domain = "stash.oktayyavuz.github.io"
    title: "Stash ayarları"
    width: Kirigami.Units.gridUnit * 34
    height: Kirigami.Units.gridUnit * 40
    minimumWidth: Kirigami.Units.gridUnit * 22
    minimumHeight: Kirigami.Units.gridUnit * 20
    pageStack.globalToolBar.style: Kirigami.ApplicationHeaderStyle.None

    property var ayar: null
    property string kisayol
    property var uygulamalar: []
    property int kart: 0
    property int igneli: 0

    function yukle() {
        Arka.iste({ k: "ayar" }, y => {
            if (!y) return
            ayar = y.ayar; kisayol = y.kisayol; kart = y.kart; igneli = y.igneli
            uygulamalar = y.uygulamalar.slice().sort((a, b) => a.ad.localeCompare(b.ad, "tr"))
        })
    }
    function yaz(ad, deger) { if (ayar && JSON.stringify(ayar[ad]) !== JSON.stringify(deger)) Arka.iste({ k: "ayarla", ad: ad, deger: deger }) }
    Component.onCompleted: yukle()
    onActiveChanged: if (active) yukle()      // kısayol Sistem Ayarları'nda değişmiş olabilir
    Connections {
        target: Arka
        function onOlay(o) {
            if (o.o === "ayar" || o.o === "degisti") kok.yukle()
            else if (o.o === "ayar-one") { kok.raise(); kok.requestActivate() }
        }
    }
    Shortcut { sequences: [StandardKey.Cancel, StandardKey.Quit]; onActivated: kok.close() }

    component Anahtar: FormCard.FormSwitchDelegate {
        property string ad
        checked: kok.ayar?.[ad] ?? false
        onToggled: { kok.yaz(ad, checked); checked = Qt.binding(() => kok.ayar?.[ad] ?? false) }
    }
    component Secim: FormCard.FormComboBoxDelegate {
        id: s
        property string ad
        property var degerler: []
        model: degerler.map(d => d[1])
        currentIndex: degerler.findIndex(d => d[0] === kok.ayar?.[ad])
        onActivated: i => { kok.yaz(ad, degerler[i][0]); currentIndex = Qt.binding(() => degerler.findIndex(d => d[0] === kok.ayar?.[ad])) }
    }

    pageStack.initialPage: FormCard.FormCardPage {
        id: sayfa
        title: "Ayarlar"
        enabled: kok.ayar !== null

        FormCard.FormHeader { title: "Deste" }
        FormCard.FormCard {
            FormCard.FormButtonDelegate {
                text: "Kısayol"
                description: kok.kisayol || "Atanmamış"
                icon.name: "preferences-desktop-keyboard"
                onClicked: Qt.openUrlExternally("systemsettings://kcm_keys")
            }
            FormCard.FormDelegateSeparator {}
            Anahtar { ad: "yapistir"; text: "Seçince hemen yapıştır"; description: "Kapalıysa kart yalnız panoya konur, yapıştırmayı sen yaparsın." }
            FormCard.FormDelegateSeparator {}
            Anahtar { ad: "az_hareket"; text: "Hareketi azalt" }
        }

        FormCard.FormHeader { title: "Geçmiş" }
        FormCard.FormCard {
            Anahtar { ad: "duraklat"; text: "Kaydı duraklat"; description: "Sürdürene kadar kopyaladıkların karta dönüşmez." }
            FormCard.FormDelegateSeparator {}
            Secim { ad: "adet"; text: "En çok"; degerler: [[50, "50 kart"], [100, "100 kart"], [300, "300 kart"], [500, "500 kart"], [1000, "1000 kart"]] }
            FormCard.FormDelegateSeparator {}
            Secim { ad: "gun"; text: "Saklama süresi"; degerler: [[1, "1 gün"], [7, "1 hafta"], [30, "1 ay"], [90, "3 ay"], [0, "Süresiz"]] }
            FormCard.FormDelegateSeparator {}
            Anahtar { ad: "resimler"; text: "Resimleri de sakla" }
            FormCard.FormDelegateSeparator {}
            Anahtar { ad: "bellekte"; text: "Yalnız bellekte tut"; description: "Geçmiş diske yazılmaz, oturum kapanınca silinir. İğneli kartlar yine diskte durur." }
            FormCard.FormDelegateSeparator {}
            FormCard.FormButtonDelegate {
                text: "Geçmişi sil"
                description: !kok.kart ? "Kart yok" : M.sayi(kok.kart) + " kart" + (kok.igneli ? ", " + M.sayi(kok.igneli) + " tanesi iğneli" : "")
                icon.name: "edit-clear-history"
                enabled: kok.kart > 0
                onClicked: { ignelilerDe.checked = false; silOnayi.open() }
            }
        }

        FormCard.FormHeader { title: "Saklanmayacak uygulamalar" }
        FormCard.FormCard {
            Anahtar { ad: "parola_yoneticileri"; text: "Parola yöneticileri"; description: "KeePassXC, Bitwarden, 1Password, KWallet ve benzerleri" }
            Repeater {
                model: kok.uygulamalar
                FormCard.FormSwitchDelegate {
                    required property var modelData
                    text: modelData.ad
                    icon.name: modelData.simge
                    checked: kok.ayar?.yoksay.includes(modelData.kimlik) ?? false
                    onToggled: {
                        const l = kok.ayar.yoksay.filter(k => k !== modelData.kimlik)
                        kok.yaz("yoksay", checked ? l.concat([modelData.kimlik]) : l)
                    }
                }
            }
        }
        FormCard.FormSectionText {
            text: kok.uygulamalar.length ? "Açık olanlardan kopyaladığın hiçbir şey karta dönüşmez. Parola olarak işaretlenen içerik hiçbir uygulamadan saklanmaz."
                : "Kopyalama yaptığın uygulamalar burada listelenir. Parola olarak işaretlenen içerik hiçbir uygulamadan saklanmaz."
        }

        FormCard.FormCard {
            Layout.topMargin: Kirigami.Units.largeSpacing * 2
            Layout.bottomMargin: Kirigami.Units.largeSpacing * 2
            FormCard.FormButtonDelegate { text: "Stash'i kapat"; description: "Yeniden açana kadar kopyaladıkların saklanmaz."; icon.name: "application-exit"; onClicked: Arka.iste({ k: "kapat" }) }
        }
    }

    Kirigami.PromptDialog {
        id: silOnayi
        title: "Geçmiş silinsin mi?"
        subtitle: "Bu geri alınamaz."
        standardButtons: Kirigami.Dialog.Cancel
        customFooterActions: Kirigami.Action {
            text: "Sil"; icon.name: "edit-delete"
            onTriggered: { Arka.iste({ k: "temizle", igneliler: ignelilerDe.checked }); silOnayi.close() }
        }
        QQC2.CheckBox { id: ignelilerDe; text: "İğneli kartları da sil"; visible: kok.igneli > 0 }
    }
}
