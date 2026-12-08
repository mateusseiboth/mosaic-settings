import QtQuick
import Mosaic.Controls

// Página de um recurso que este telefone não tem: os controles aparecem
// desligados, com uma frase dizendo isso. `title` é a categoria e
// `header` o nome da página.
SettingsPage {
    id: page

    // Cabeçalhos dos liga/desliga que a página teria.
    property var toggles: []

    Label {
        width: parent.width
        text: "Não disponível neste telefone."
        textStyle: "subtle"
    }

    Repeater {
        model: page.toggles
        delegate: ToggleSwitch {
            required property string modelData
            width: parent.width
            header: modelData
            enabled: false
        }
    }
}
