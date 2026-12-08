import QtQuick
import Mosaic.Controls

// Opções de entrada. O PIN do Mosaic é a senha do usuário; trocá-la pede a
// senha atual no terminal, então aqui só se diz como fazer.
SettingsPage {
    id: page
    title: "Contas"
    header: "opções de entrada"

    Label { text: "PIN"; textStyle: "mediumLarge" }
    Label {
        width: parent.width
        text: "Para alterar seu PIN, abra o Terminal e digite passwd."
        textStyle: "subtle"
    }
    Button {
        text: "alterar"
        enabled: false
    }
}
