import QtQuick
import Mosaic.Controls

// Caixa presa ao alto da tela para digitar um texto (nome do telefone,
// nome da conta…), escurecendo o resto. Voltar ou tocar fora cancela.
Item {
    id: dialog

    property string title
    property string label
    property alias echoMode: field.echoMode
    property alias inputMethodHints: field.inputMethodHints
    property string acceptText: "salvar"
    // Mensagem embaixo do campo (texto inválido).
    property string hint
    property bool open: false

    signal accepted(string text)

    function show(initial) {
        field.text = initial || ""
        hint = ""
        open = true
        field.forceActiveFocus()
    }
    function close() { open = false }

    anchors.fill: parent
    z: 100
    visible: open

    Keys.onBackPressed: (e) => { dialog.close(); e.accepted = true }
    Keys.onEscapePressed: (e) => { dialog.close(); e.accepted = true }

    Rectangle {
        anchors.fill: parent
        color: "#99000000"
        MouseArea { anchors.fill: parent; onClicked: dialog.close() }
    }

    Rectangle {
        width: parent.width
        height: content.height + Theme.pageMargin * 2
        color: Theme.chrome
        MouseArea { anchors.fill: parent }

        Column {
            id: content
            x: Theme.pageMargin
            y: Theme.pageMargin
            width: parent.width - Theme.pageMargin * 2
            spacing: Theme.margin * 1.5

            Label { width: parent.width; text: dialog.title; textStyle: "large"; visible: text.length > 0 }
            TextBox {
                id: field
                width: parent.width
                header: dialog.label
                onAccepted: dialog.accepted(field.text)
            }
            Label { width: parent.width; text: dialog.hint; color: Theme.error; visible: text.length > 0 }
            Row {
                // Buttons are Tilts, where `content` means Tilt's own property:
                // size them from the row instead.
                width: parent.width
                spacing: Theme.margin
                Button {
                    width: (parent.width - Theme.margin) / 2
                    text: dialog.acceptText
                    onClicked: dialog.accepted(field.text)
                }
                Button {
                    width: (parent.width - Theme.margin) / 2
                    text: "cancelar"
                    onClicked: dialog.close()
                }
            }
        }
    }
}
