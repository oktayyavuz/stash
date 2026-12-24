import QtQuick

Text {
    font.family: Tema.aile
    font.pixelSize: 14
    font.weight: Font.Medium
    color: Tema.yazi
    elide: Text.ElideRight
    textFormat: Text.PlainText      // kopyalanan içerik hiçbir zaman biçim olarak yorumlanmaz
    renderType: Text.QtRendering
}
