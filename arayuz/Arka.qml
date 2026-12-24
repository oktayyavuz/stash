pragma Singleton
import QtQuick
import org.kde.plasma.workspace.dbus as DBus

// Arka plandaki stash süreciyle konuşur.
Item {
    id: kok
    readonly property string hizmet: "io.github.oktayyavuz.stash"
    property bool bagli: true           // testlerde kapatılır
    property bool azHareket: false
    property bool duraklat: false
    signal olay(var o)

    function iste(i, tamam) {
        if (!bagli) return
        DBus.SessionBus.asyncCall({ service: hizmet, path: "/io/github/oktayyavuz/stash", iface: hizmet, member: "Istek", arguments: [JSON.stringify(i)] },
            y => { if (tamam) { let d = null; try { d = JSON.parse(String(y.value)) } catch (e) {} tamam(d) } },
            y => { console.warn("istek olmadı:", i.k); if (tamam) tamam(null) })
    }
    DBus.SignalWatcher {
        enabled: kok.bagli
        busType: DBus.BusType.Session
        service: kok.hizmet; path: "/io/github/oktayyavuz/stash"; iface: kok.hizmet
        function dbusOlay(j) { kok.olay(JSON.parse(String(j))) }
    }
}
