pragma Singleton
import QtQuick
import org.kde.kirigami.platform as Platform

// Renk, yazı ve süreler tek yerde.
QtObject {
    readonly property color raf: "#17182c"          // alttaki şerit
    readonly property color yuzey: "#23253f"        // menü, giriş alanı, düğme
    readonly property color yuzeyUst: "#30335a"
    readonly property color cizgi: "#363a63"
    readonly property color yazi: "#f4f2ee"
    readonly property color soluk: "#a9abc4"
    readonly property color vurgu: "#ffbf3c"        // tek vurgu: seçim, iğne, odak
    readonly property color murekkep: "#17182c"

    readonly property color kagit: "#f6f4ef"
    readonly property color kagitYazi: "#1c1d30"
    readonly property color kagitSoluk: "#63657c"
    readonly property color kodZemin: "#1e2038"

    readonly property bool duragan: Arka.azHareket || Platform.Units.longDuration <= 1
    function sure(ms) { return duragan ? 0 : ms }

    property list<FontLoader> _yazilar: [
        FontLoader { source: Qt.resolvedUrl("yazi/Onest_500Medium.ttf") },
        FontLoader { source: Qt.resolvedUrl("yazi/Onest_600SemiBold.ttf") },
        FontLoader { source: Qt.resolvedUrl("yazi/Onest_700Bold.ttf") }
    ]
    readonly property string aile: "Onest"
    readonly property string esAralik: Platform.Theme.fixedWidthFont.family || "monospace"
}
