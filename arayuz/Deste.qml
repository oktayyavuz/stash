import QtQuick
import org.kde.kirigami.primitives as Primitives
import "mantik.js" as M

// Destenin tamamı: kartların dizilişi, seçim, arama, klavye ve fare.
Item {
    id: kok
    property var tumu: []                // bütün kartlar, yeniden eskiye
    property var kartlar: []             // süzülmüş olanlar
    property string suzgec
    property var hedef: null
    property int sec: 0
    property double simdi: Date.now()
    property bool acik: false            // açılma ve kapanma animasyonunu yürütür
    property bool yaziyor: false         // rakam ve boşluk aramaya mı gitsin?
    property bool yuklendi: false
    property bool surukleniyor: false
    property var bekleyen: null          // basılı tuş bırakılınca yapılacak iş
    property var ucan: null              // seçilip yapıştırılan kart
    readonly property alias sorgu: raf.sorgu
    readonly property var secili: kartlar[sec] ?? null

    signal kapanIstendi()
    signal kapandi()
    signal yapistirIstendi(int id, bool duz)
    signal panoIstendi(int id, bool duz)
    signal suruklemeBasladi()

    // --- Ölçüler ------------------------------------------------------------------------------
    readonly property int rafY: 64
    readonly property int kartG: height < 640 ? 176 : 204
    readonly property int kartY: height < 640 ? 216 : 262
    readonly property int adim: kartG - 24
    readonly property int gomme: 42      // kartın rafın arkasında kalan kısmı
    readonly property int kalkis: gomme + 14
    readonly property int ustY: height - rafY + gomme - kartY
    readonly property int gorunen: M.sigan(width, kartG, adim)
    readonly property real tamGorunen: Math.min(gorunen, kartlar.length)
    readonly property int yuva: gorunen + 4
    readonly property var olcu: ({ adim: adim, itme: 34 + (secGenislik - kartG) / 2, kalkis: kalkis, inis: 28 / Math.pow(gorunen / 2, 2), enCokInis: 34, aci: 6.5 / (gorunen / 2), gizli: kartY + kalkis })
    readonly property real secGenislik: M.dogalGenislik(secili, kartG, kartY, Math.min(420, width * 0.4))

    property real hedefMerkez: 0
    property real merkez: hedefMerkez
    property real secKonum: sec
    property real secG: secGenislik
    property bool atla: false            // açılırken ve süzerken konumlar anında yerleşsin
    Behavior on merkez { enabled: !kok.atla; NumberAnimation { duration: Tema.sure(260); easing.type: Easing.OutCubic } }
    Behavior on secKonum { enabled: !kok.atla; NumberAnimation { duration: Tema.sure(190); easing.type: Easing.OutCubic } }
    Behavior on secG { enabled: !kok.atla; NumberAnimation { duration: Tema.sure(190); easing.type: Easing.OutCubic } }

    // Açılış: 0 → 1. Kapanışta geri gider.
    property real t: 0
    NumberAnimation { id: gelis; target: kok; property: "t"; to: 1; duration: Tema.sure(430) }
    NumberAnimation { id: gidis; target: kok; property: "t"; to: 0; duration: Tema.sure(170); easing.type: Easing.InQuad; onFinished: kok.kapandi() }
    property real rafT: acik ? 1 : 0
    Behavior on rafT { NumberAnimation { duration: Tema.sure(kok.acik ? 200 : 170); easing.type: Easing.OutCubic } }
    // Süzgeç ya da arama değişince kartlar kısa bir hareketle yeniden dizilir.
    property real dizilis: 1
    NumberAnimation { id: diz; target: kok; property: "dizilis"; from: 0; to: 1; duration: Tema.sure(200); easing.type: Easing.OutCubic }
    // Silinen kartın yeri kayarak kapanır.
    property int bosYer: -1
    property real bosluk: 0
    NumberAnimation { id: kapat; target: kok; property: "bosluk"; from: 1; to: 0; duration: Tema.sure(220); easing.type: Easing.OutCubic }

    function ac(kartListesi, hedefPencere) {
        simdi = Date.now()
        atla = true
        hedef = hedefPencere; suzgec = ""; raf.temizle(); menu.acik = false; onizleme.acik = false; onizleme.kart = null
        yaziyor = false; bekleyen = null; ucan = null; surukleniyor = false; raf.silinen = ""; bosluk = 0
        fare.son = null
        tumu = kartListesi; kartlar = kartListesi; sec = 0; hedefMerkez = M.merkez(0, kartlar.length, gorunen)
        yuklendi = true
        atla = false
        acik = true; gidis.stop(); dizilis = 1; gelis.restart()
        raf.giris.forceActiveFocus()
    }
    // Görünmeden bir kez çizilsin diye örnek kartlar (bkz. main.qml)
    function isin() {
        const k = (id, tur, ek) => Object.assign({ id: id, tur: tur, ad: "", zaman: Date.now(), ozet: "ısınma", harf: 6, satir: 1, dosyalar: [] }, ek)
        ac([k(1, "yazi"), k(2, "kod", { dil: "Bash" }), k(3, "renk", { renk: [90, 90, 90, 255] }), k(4, "baglanti", { alan: "a", yol: "/b" }), k(5, "resim", { kucuk: "data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///ywAAAAAAQABAAACAUwAOw==", g: 2, y: 1 })], null)
    }
    function kapan() {
        if (!acik) return
        acik = false; menu.acik = false; onizleme.acik = false
        gelis.stop(); gidis.restart()
    }

    // Animasyonsuz kapat
    function birak() { acik = false; gelis.stop(); gidis.stop(); t = 0 }

    // --- Liste --------------------------------------------------------------------------------
    // Açıkken gelen yeni liste: seçili kart yerinde kalsın.
    function yenile(liste) { simdi = Date.now(); tumu = liste; suz(true) }
    property int _istek: 0
    function suz(yerinde) {
        const s = raf.sorgu.trim(), n = ++_istek
        const uygula = l => {
            if (n !== _istek) return
            const id = secili?.id, eski = sec
            if (!yerinde) atla = true
            kartlar = l
            let y = yerinde ? l.findIndex(k => k.id === id) : 0
            if (y < 0) y = Math.min(eski, l.length - 1)
            sec = Math.max(0, y)
            hedefMerkez = yerinde ? M.secileneKay(hedefMerkez, sec, l.length, gorunen) : M.merkez(0, l.length, gorunen)
            atla = false
            if (!yerinde) diz.restart()
            if (onizleme.acik && secili !== onizleme.kart) secili ? onizleme.kart = secili : onizleme.acik = false
        }
        if (!s && !suzgec) return uygula(tumu)
        Arka.iste({ k: "ara", s: s, tur: suzgec }, y => {
            const h = {}, p = y?.parcalar ?? []
            for (const k of tumu) h[k.id] = k
            uygula((y?.kartlar ?? []).map((id, i) => h[id] && p[i] ? Object.assign({}, h[id], { ozet: p[i] }) : h[id]).filter(k => k))
        })
    }
    function suzgecSec(id) { if (id !== suzgec) { suzgec = id; suz(false) } }

    function git(i, kaydirma) {
        if (!kartlar.length) return
        sec = M.sinirla(i, 0, kartlar.length - 1)
        if (!kaydirma) hedefMerkez = M.secileneKay(hedefMerkez, sec, kartlar.length, gorunen)
        if (onizleme.acik) onizleme.kart = secili
    }
    // Ekranda duran ilk dokuz kart 1-9 ile seçilir.
    readonly property int ilkGorunen: Math.ceil(M.merkez(hedefMerkez, kartlar.length, gorunen) - (tamGorunen - 1) / 2 - 0.01)
    function numara(i) { const n = i - ilkGorunen + 1; return !yaziyor && n >= 1 && n <= 9 && n <= tamGorunen ? n : 0 }

    // --- İşler --------------------------------------------------------------------------------
    // Shift gibi bir tuş basılıyken Ctrl+V gönderilirse başka kısayola dönüşür; bırakılmasını bekle.
    function kullan(kart, duz, yalnizPano, tuslar) {
        if (!kart || bekleyen || !acik) return
        bekleyen = { id: kart.id, duz: duz, pano: yalnizPano }
        ucan = kart.id
        if (tuslar & (Qt.ShiftModifier | Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier)) birakma.restart()
        else bekleyeniYap()
    }
    function bekleyeniYap() {
        birakma.stop()
        const b = bekleyen
        if (!b) return
        bekleyen = null
        if (b.pano) panoIstendi(b.id, b.duz); else yapistirIstendi(b.id, b.duz)
        kapan()
    }
    Timer { id: birakma; interval: 1500; onTriggered: { if (kok.bekleyen) kok.bekleyen.pano = true; kok.bekleyeniYap() } }

    function sil(kart) {
        if (!kart) return
        bosYer = sec
        Arka.iste({ k: "sil", id: kart.id })
        kartlar = kartlar.filter(k => k.id !== kart.id)
        tumu = tumu.filter(k => k.id !== kart.id)
        if (bosYer >= kartlar.length) { atla = true; sec = Math.max(0, kartlar.length - 1); atla = false } else kapat.restart()
        hedefMerkez = M.merkez(hedefMerkez, kartlar.length, gorunen)
        raf.silinen = "Kart silindi"; silinenSuresi.restart()
        if (onizleme.acik) { if (secili) onizleme.kart = secili; else onizleme.acik = false }
    }
    Timer { id: silinenSuresi; interval: 6000; onTriggered: raf.silinen = "" }
    function geriAl() { if (raf.silinen === "") return; Arka.iste({ k: "geri" }); raf.silinen = "" }
    function ignele(kart) { if (kart) Arka.iste({ k: "igne", id: kart.id, deger: !kart.igne }) }
    function tasi(yon) {
        if (suzgec !== "igneli" || !secili) return
        const y = sec + yon
        if (y < 0 || y >= kartlar.length) return
        const l = kartlar.slice(); const k = l.splice(sec, 1)[0]; l.splice(y, 0, k)
        kartlar = l; git(y)
        Arka.iste({ k: "tasi", id: k.id, sira: y })
    }
    function adVer(kart) { if (kart) { menu.acik = false; raf.adBasla(kart) } }
    function onizle() {
        if (onizleme.acik) { onizleme.acik = false; return }
        if (!secili) return
        const sol = width / 2 + (sec - merkez) * adim - secG / 2
        onizleme.kaynak = Qt.rect(M.sinirla(sol, 24, Math.max(24, width - 24 - secG)), ustY - kalkis, secG, kartY)
        onizleme.kart = secili; onizleme.acik = true
    }
    function menuAc(x) {
        const k = secili
        if (!k) return
        const l = [{ ad: "Yapıştır", simge: "edit-paste", kisayol: "Enter", is: "yapistir" }]
        if (k.bicimli || k.tur === "dosya") l.push({ ad: k.tur === "dosya" ? "Yolunu yapıştır" : "Düz metin yapıştır", simge: "edit-paste", kisayol: "Shift+Enter", is: "duz" })
        l.push({ ad: "Yalnız panoya koy", simge: "edit-copy", kisayol: "Ctrl+C", is: "pano" })
        l.push({ ad: "Büyük göster", simge: "document-preview", kisayol: "Boşluk", is: "onizle" })
        if (k.tur === "baglanti") l.push({ ad: "Tarayıcıda aç", simge: "internet-services", is: "ac" })
        l.push({ ad: k.igne ? "İğneyi çıkar" : "İğnele", simge: "window-pin", kisayol: "Ctrl+P", is: "igne" })
        l.push({ ad: "Ad ver", simge: "edit-rename", kisayol: "F2", is: "ad" })
        l.push({ ad: "Sil", simge: "edit-delete", kisayol: "Delete", is: "sil" })
        menu.satirlar = l; menu.sec = -1
        menu.x = M.sinirla(x - menu.width / 2, 12, width - menu.width - 12)
        menu.acik = true
    }
    function menuIsi(is) {
        menu.acik = false
        const k = secili
        if (is === "yapistir") kullan(k, false, false, 0)
        else if (is === "duz") kullan(k, true, false, 0)
        else if (is === "pano") kullan(k, false, true, 0)
        else if (is === "onizle") onizle()
        else if (is === "ac") { Qt.openUrlExternally(/^https?:|^ftp:/i.test(k.ozet) ? k.ozet : "https://" + k.ozet); kapanIstendi() }
        else if (is === "igne") ignele(k)
        else if (is === "ad") adVer(k)
        else if (is === "sil") sil(k)
    }

    // --- Klavye -------------------------------------------------------------------------------
    function tus(o) {
        o.accepted = true
        if (bekleyen) return
        if (menu.acik) { menu.tus(o); if (o.accepted) return; menu.acik = false; o.accepted = true }
        const c = o.modifiers & Qt.ControlModifier, s = o.modifiers & Qt.ShiftModifier, a = o.modifiers & Qt.AltModifier
        if (o.modifiers & Qt.MetaModifier) return
        if (raf.adVeriliyor) {
            if (o.key === Qt.Key_Escape) raf.adBitir(false)
            else if (o.key === Qt.Key_Return || o.key === Qt.Key_Enter) raf.adBitir(true)
            else o.accepted = false
            return
        }
        const rakam = o.key >= Qt.Key_1 && o.key <= Qt.Key_9 ? o.key - Qt.Key_0 : 0
        switch (o.key) {
        case Qt.Key_Escape:
            if (onizleme.acik) onizleme.acik = false
            else if (raf.sorgu !== "") raf.temizle()
            else kapanIstendi()
            return
        case Qt.Key_Return: case Qt.Key_Enter: kullan(secili, !!s, false, o.modifiers); return
        case Qt.Key_Left: yaziyor = false; if (c) tasi(-1); else git(sec - 1); return
        case Qt.Key_Right: yaziyor = false; if (c) tasi(1); else git(sec + 1); return
        case Qt.Key_Up: if (onizleme.acik) onizleme.kaydir(-90); return
        case Qt.Key_Down: if (onizleme.acik) onizleme.kaydir(90); return
        case Qt.Key_PageUp: if (onizleme.acik) onizleme.kaydir(-500); else { yaziyor = false; git(sec - gorunen + 1) } return
        case Qt.Key_PageDown: if (onizleme.acik) onizleme.kaydir(500); else { yaziyor = false; git(sec + gorunen - 1) } return
        case Qt.Key_Home: yaziyor = false; git(0); return
        case Qt.Key_End: yaziyor = false; git(kartlar.length - 1); return
        case Qt.Key_Delete: sil(secili); return
        case Qt.Key_F2: adVer(secili); return
        case Qt.Key_Menu: menuAc(width / 2 + (sec - merkez) * adim); return
        case Qt.Key_Tab: case Qt.Key_Backtab: {
            const l = raf.suzgecler.map(x => x.id), i = l.indexOf(suzgec)
            suzgecSec(l[(i + (o.key === Qt.Key_Backtab || s ? l.length - 1 : 1)) % l.length])
            return
        }
        case Qt.Key_Space: if (!yaziyor && !c && !a) { onizle(); return } break
        }
        if (c && o.key === Qt.Key_P) return ignele(secili)
        if (c && o.key === Qt.Key_Z) return geriAl()
        if (c && o.key === Qt.Key_C && raf.giris.selectedText === "") return kullan(secili, false, true, o.modifiers)
        if (c && o.key === Qt.Key_F) { yaziyor = true; return }
        if (rakam && !c && !s && (a || !yaziyor)) {
            const i = ilkGorunen + rakam - 1
            if (rakam <= tamGorunen && i < kartlar.length) { git(i, true); kullan(kartlar[i], false, false, o.modifiers) }
            return
        }
        // Geri kalanı arama kutusunundur.
        if (o.text !== "" && !c && !a && o.key !== Qt.Key_Backspace) { yaziyor = true; if (onizleme.acik) onizleme.acik = false }
        o.accepted = false
    }
    Keys.onReleased: o => {
        if (!bekleyen) return
        const giden = { [Qt.Key_Shift]: Qt.ShiftModifier, [Qt.Key_Control]: Qt.ControlModifier, [Qt.Key_Alt]: Qt.AltModifier, [Qt.Key_Meta]: Qt.MetaModifier }[o.key] ?? 0
        if (!((o.modifiers & ~giden) & (Qt.ShiftModifier | Qt.ControlModifier | Qt.AltModifier | Qt.MetaModifier))) bekleyeniYap()
    }

    // --- Fare ---------------------------------------------------------------------------------
    MouseArea {
        id: fare
        property var son: null
        property point basildi
        property bool basiliKart: false
        property real birikme: 0
        anchors.fill: parent
        hoverEnabled: true
        acceptedButtons: Qt.LeftButton | Qt.RightButton
        function ustunde(x, y) {
            const i = M.altindaki(x, kok.width / 2, kok.adim, kok.merkez, kok.kartlar.length)
            if (i < 0) return -1
            // Kalkmış geniş kartın kenarı komşusunun yerine taşar
            const s = kok.width / 2 + (kok.sec - kok.merkez) * kok.adim
            const j = Math.abs(x - s) < kok.secG / 2 ? kok.sec : i
            return y > kok.ustY - (j === kok.sec ? kok.kalkis : -36) - 6 ? j : -1
        }
        onPositionChanged: m => {
            // Deste farenin altında açılınca seçim kendiliğinden kaymasın
            if (!son) { son = Qt.point(m.x, m.y); return }
            if (Math.abs(m.x - son.x) + Math.abs(m.y - son.y) < 3) return
            son = Qt.point(m.x, m.y)
            if (menu.acik || onizleme.acik || kok.bekleyen || raf.adVeriliyor) return
            if (pressed && basiliKart) {
                if (Math.hypot(m.x - basildi.x, m.y - basildi.y) > 12) { basiliKart = false; tasiyici.basla(kok.secili) }
                return
            }
            const i = ustunde(m.x, m.y)
            if (i >= 0 && i !== kok.sec) kok.git(i, true)
        }
        onPressed: m => {
            basiliKart = false
            if (menu.acik) { menu.acik = false; basildi = Qt.point(-1, -1); return }
            basildi = Qt.point(m.x, m.y)
            const i = ustunde(m.x, m.y)
            if (i < 0) return
            kok.git(i, true)
            if (m.button === Qt.RightButton) kok.menuAc(m.x)
            else { basiliKart = true; tasiyici.hazirla(kok.secili) }
        }
        onReleased: m => {
            if (basildi.x < 0 || m.button === Qt.RightButton) return
            if (baslat.running) { baslat.stop(); kok.surukleniyor = false; kok.kapanIstendi(); return }
            if (basiliKart) { basiliKart = false; kok.kullan(kok.secili, !!(m.modifiers & Qt.ShiftModifier), false, m.modifiers) }
            else if (!kok.surukleniyor && ustunde(m.x, m.y) < 0 && ustunde(basildi.x, basildi.y) < 0) { if (onizleme.acik) onizleme.acik = false; else kok.kapanIstendi() }
        }
        onWheel: w => {
            if (menu.acik) menu.acik = false
            const d = Math.abs(w.angleDelta.y) >= Math.abs(w.angleDelta.x) ? w.angleDelta.y : w.angleDelta.x
            birikme -= d / 120
            const n = Math.trunc(birikme)
            if (!n) return
            birikme -= n
            if (onizleme.acik || kok.kartlar.length <= kok.gorunen) return kok.git(kok.sec + n)
            const once = kok.hedefMerkez
            kok.hedefMerkez = M.merkez(kok.hedefMerkez + n, kok.kartlar.length, kok.gorunen)
            const kayan = kok.hedefMerkez - once
            kok.git(kok.sec + (Math.abs(kayan) >= 1 ? Math.round(kayan) : n), true)
        }
    }
    // Kartı başka pencereye sürükleme
    Item {
        id: tasiyici
        property var icerik: null
        property var resim: null
        Drag.dragType: Drag.Automatic
        Drag.supportedActions: Qt.CopyAction
        Drag.proposedAction: Qt.CopyAction
        Drag.onDragFinished: { kok.surukleniyor = false; kok.kapanIstendi() }
        function hazirla(k) {
            icerik = null
            Arka.iste({ k: "icerik", id: k.id }, i => { if (i && i.id === k.id) icerik = i })
            for (const c of yuvalar.children) if (c.kart?.id === k.id) c.grabToImage(r => { resim = r; tasiyici.Drag.imageSource = r.url }, Qt.size(c.width * 0.6, c.height * 0.6))
        }
        function basla(k) {
            if (!k || !icerik || kok.surukleniyor) return
            const v = {}
            if (k.tur === "resim") v["text/uri-list"] = k.resim + "\r\n"
            else if (k.tur === "dosya") v["text/uri-list"] = icerik.liste
            else {
                v["text/plain"] = icerik.metin
                if (k.tur === "baglanti") v["text/uri-list"] = icerik.metin.trim() + "\r\n"
            }
            Drag.mimeData = v
            Drag.hotSpot = Qt.point(40, 30)
            kok.surukleniyor = true
            kok.suruklemeBasladi()
            baslat.start()
        }
        // Sürükleme başlayınca pencere çizilemez; önce aşağı çekilmiş hali ekrana yansımalı.
        Timer { id: baslat; interval: 70; onTriggered: if (kok.surukleniyor) tasiyici.Drag.active = true }
    }

    // --- Çizim --------------------------------------------------------------------------------
    Item {
        id: yuvalar
        anchors.fill: parent
        Repeater {
            model: kok.yuva
            Item {
                id: y
                required property int index
                readonly property int i: M.yuvaninKarti(index, kok.yuva, kok.merkez)
                readonly property var kart: i >= 0 && i < kok.kartlar.length ? kok.kartlar[i] : null
                readonly property real kayma: kok.bosluk > 0 && i >= kok.bosYer ? kok.bosluk : 0
                readonly property real u: i - kok.merkez + kayma
                readonly property real e: kok.acik ? M.acilis(kok.t, u, 0.05) : kok.t
                readonly property var yer: M.yer(u, i - kok.secKonum + kayma, e, kok.olcu)
                readonly property bool ucuyor: !kok.acik && !!kart && kart.id === kok.ucan
                visible: !!kart && kok.t > 0
                width: kok.kartG + (kok.secG - kok.kartG) * yer.kalk; height: kok.kartY
                readonly property real sol: kok.width / 2 + yer.x - width / 2
                // Genişleyen kart ekranın kenarından taşmasın
                x: sol + (M.sinirla(sol, 24, Math.max(24, kok.width - 24 - width)) - sol) * yer.kalk
                y: kok.ustY + (ucuyor ? -kok.kalkis - 70 * (1 - kok.t) : yer.y) + (1 - kok.dizilis) * 26
                z: yer.kalk > 0.5 ? 1000 : i
                rotation: yer.aci
                opacity: ucuyor ? kok.t : 0.25 + 0.75 * kok.dizilis
                transformOrigin: Item.Bottom
                Kart {
                    anchors.fill: parent
                    kart: y.kart
                    simdi: kok.simdi
                    secili: y.i === kok.sec && kok.acik
                    numara: kok.numara(y.i)
                }
            }
        }
    }

    // Boş deste ve sonuçsuz arama
    Rectangle {
        id: bosKart
        visible: kok.yuklendi && kok.kartlar.length === 0 && kok.t > 0
        width: Math.min(460, kok.width - 48); height: 196 + kok.gomme
        x: (kok.width - width) / 2
        y: kok.height - kok.rafY + kok.gomme - height + (1 - M.acilis(kok.t, 0, 0)) * kok.kartY
        radius: 12; color: Tema.yuzey; border { width: 1; color: Tema.cizgi }
        MouseArea { anchors.fill: parent }
        Column {
            x: 24; y: 24; width: parent.width - 48; spacing: 10
            Yazi {
                width: parent.width; font.pixelSize: 21; font.weight: Font.Bold; wrapMode: Text.Wrap; maximumLineCount: 2
                text: kok.tumu.length === 0 ? (Arka.duraklat ? "Kayıt duraklatıldı" : "Deste boş") : raf.sorgu.trim() ? `“${raf.sorgu.trim()}” bulunamadı` : "Burada kart kalmadı"
            }
            Yazi {
                width: parent.width; color: Tema.soluk; wrapMode: Text.Wrap; font.pixelSize: 15; lineHeight: 1.3
                text: kok.tumu.length === 0 ? (Arka.duraklat ? "Sürdürene kadar kopyaladıkların tutulmaz." : "Bir şey kopyala, ilk kartın olsun.")
                    : kok.suzgec ? "Yalnız " + (raf.suzgecler.find(s => s.id === kok.suzgec)?.ad ?? "") + " kartlarına bakıldı." : "Daha kısa bir sözcük dene."
            }
            Dugme {
                visible: kok.tumu.length > 0
                yazi: kok.suzgec ? "Bütün kartlara bak" : "Aramayı temizle"; vurgulu: true
                onTiklandi: { if (kok.suzgec) kok.suzgecSec(""); else raf.temizle() }
            }
        }
    }

    Onizleme { id: onizleme; anchors { left: parent.left; right: parent.right; top: parent.top } height: kok.ustY - kok.kalkis }

    Raf {
        id: raf
        property string sorgu
        property var adlanan: null
        property string _yedek
        width: parent.width; height: kok.rafY
        y: kok.height - height * kok.rafT
        hedef: kok.hedef
        suzgecler: M.suzgecler(kok.tumu, kok.suzgec)
        suzgec: kok.suzgec
        secimVar: !!kok.secili
        giris.onTextChanged: if (!adVeriliyor && giris.text !== sorgu) { sorgu = giris.text; if (!sorgu) kok.yaziyor = false; kok.suz(false) }
        onTus: o => kok.tus(o)
        onSuzgecSecildi: id => kok.suzgecSec(id)
        onAyarlarIstendi: { Arka.iste({ k: "ayarlar" }); kok.kapanIstendi() }
        onDuraklatIstendi: Arka.iste({ k: "ayarla", ad: "duraklat", deger: !Arka.duraklat })
        onGeriAlIstendi: kok.geriAl()
        function temizle() { adVeriliyor = false; if (giris.text === "") { if (sorgu) { sorgu = ""; kok.suz(false) } } else giris.text = ""; kok.yaziyor = false }
        function adBasla(k) { _yedek = sorgu; adlanan = k; adVeriliyor = true; giris.text = k.ad; giris.selectAll() }
        function adBitir(kaydet) {
            if (kaydet) Arka.iste({ k: "ad", id: adlanan.id, ad: giris.text })
            giris.text = _yedek; adVeriliyor = false; adlanan = null
        }
    }
    Menu { id: menu; y: kok.ustY - kok.kalkis - height + 60; onSecildi: is => kok.menuIsi(is) }
}
