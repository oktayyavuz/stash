import QtQuick
import QtTest
import "../arayuz"

// Destenin klavye ve fare davranışı. Arka süreç ve pencere sistemi gerekmez.
TestCase {
    id: t
    name: "Deste"
    when: windowShown
    width: 1600; height: 1000
    visible: true

    Deste { id: deste; anchors.fill: parent }
    SignalSpy { id: yapistir; target: deste; signalName: "yapistirIstendi" }
    SignalSpy { id: pano; target: deste; signalName: "panoIstendi" }
    SignalSpy { id: kapan; target: deste; signalName: "kapanIstendi" }

    function kart(id, ek) { return Object.assign({ id: id, tur: "yazi", ad: "", ozet: "Kart " + id, zaman: Date.now(), harf: 6, satir: 1, dosyalar: [], boyut: 6 }, ek) }
    function initTestCase() { Arka.bagli = false; Arka.azHareket = true }
    function init() {
        const l = []; for (let i = 1; i <= 40; i++) l.push(kart(i))
        deste.kapan(); wait(1)
        deste.ac(l, { ad: "Deneme", simge: "" })
        yapistir.clear(); pano.clear(); kapan.clear()
    }

    function test_oklar() {
        keyClick(Qt.Key_Right); keyClick(Qt.Key_Right); compare(deste.secili.id, 3)
        keyClick(Qt.Key_Left); compare(deste.secili.id, 2)
        keyClick(Qt.Key_End); compare(deste.secili.id, 40); keyClick(Qt.Key_Right); compare(deste.secili.id, 40)
        keyClick(Qt.Key_Home); compare(deste.secili.id, 1); keyClick(Qt.Key_Left); compare(deste.secili.id, 1)
    }
    function test_enter() {
        keyClick(Qt.Key_Right); keyClick(Qt.Key_Return)
        compare(yapistir.count, 1); compare(yapistir.signalArguments[0][0], 2); compare(yapistir.signalArguments[0][1], false)
        verify(!deste.acik)
    }
    function test_shift_enter_tus_birakilinca_yapistirir() {
        keyPress(Qt.Key_Return, Qt.ShiftModifier); compare(yapistir.count, 0)
        keyRelease(Qt.Key_Shift, Qt.ShiftModifier)
        compare(yapistir.count, 1); compare(yapistir.signalArguments[0][1], true)
    }
    function test_rakam() {
        keyClick(Qt.Key_4); compare(yapistir.signalArguments[0][0], 4)
    }
    function test_rakam_ekranda_gorunene_gore() {
        keyClick(Qt.Key_End); const ilk = deste.ilkGorunen
        keyClick(Qt.Key_1); compare(yapistir.signalArguments[0][0], ilk + 1)
    }
    function test_yazarken_rakam_ve_bosluk_aramaya_gider() {
        keyClick("a"); keyClick(Qt.Key_Space); keyClick("4")
        compare(deste.sorgu, "a 4"); compare(yapistir.count, 0)
        keyClick(Qt.Key_Escape); compare(deste.sorgu, ""); compare(kapan.count, 0)
        keyClick(Qt.Key_Escape); compare(kapan.count, 1)
    }
    function test_silme() {
        keyClick(Qt.Key_Right); keyClick(Qt.Key_Delete)
        compare(deste.kartlar.length, 39); compare(deste.secili.id, 3)
        keyClick(Qt.Key_End); keyClick(Qt.Key_Delete); compare(deste.secili.id, 39)
    }
    function test_son_kart_da_silinir() {
        deste.ac([kart(1)], null); keyClick(Qt.Key_Delete)
        compare(deste.kartlar.length, 0); compare(deste.secili, null)
        keyClick(Qt.Key_Delete); keyClick(Qt.Key_Return); keyClick(Qt.Key_Space); keyClick(Qt.Key_Right); keyClick(Qt.Key_F2)
        compare(yapistir.count, 0)
    }
    function test_yeni_kart_gelince_secim_yerinde_kalir() {
        keyClick(Qt.Key_Right); deste.yenile([kart(99)].concat(deste.tumu)); compare(deste.secili.id, 2)
    }
    function test_fare() {
        const x = deste.width / 2 + (2 - deste.merkez) * deste.adim, y = deste.ustY + 80
        mouseMove(deste, x, y); mouseClick(deste, x, y); compare(yapistir.signalArguments[0][0], 3)
    }
    function test_disari_tik_kapatir() { mouseClick(deste, 800, 100); compare(kapan.count, 1); compare(yapistir.count, 0) }
    function test_tekerlek() {
        mouseWheel(deste, 800, 900, 0, -120); verify(deste.sec > 0 && deste.sec < 3)
        for (let i = 0; i < 60; i++) mouseWheel(deste, 800, 900, 0, -120)
        compare(deste.secili.id, 40)
        for (let i = 0; i < 60; i++) mouseWheel(deste, 800, 900, 0, 120)
        compare(deste.secili.id, 1)
    }
    function test_ctrl_c_yalniz_pano() {
        keyPress(Qt.Key_C, Qt.ControlModifier); keyRelease(Qt.Key_Control, Qt.ControlModifier)
        compare(pano.count, 1); compare(yapistir.count, 0)
    }
}
