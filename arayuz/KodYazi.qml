import QtQuick
import org.kde.syntaxhighlighting

// Renklendirilmiş kod. Modül yoksa Loader bunun yerine düz yazı gösterir.
TextEdit {
    id: kok
    property string dil
    readOnly: true
    activeFocusOnPress: false
    selectByMouse: false
    font.family: Tema.esAralik
    font.pixelSize: 13
    color: "#e6e6f2"
    textFormat: TextEdit.PlainText
    SyntaxHighlighter {
        textEdit: kok
        repository: Repository
        definition: kok.dil
        theme: Repository.defaultTheme(Repository.DarkTheme)
    }
}
