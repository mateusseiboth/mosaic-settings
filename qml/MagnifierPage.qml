import QtQuick
import Mosaic.Controls

// Lupa: amplia a tela inteira (shell.ini magnifier; o shell faz o zoom).
SettingsPage {
    id: page
    title: "Facilidade de acesso"
    header: "lupa"

    ConfigValue { id: magnifier; backend: page.backend; key: "magnifier"; fallback: "false" }

    ToggleSwitch {
        width: parent.width
        header: "Lupa"
        autoToggle: false
        checked: magnifier.isOn
        onToggled: magnifier.set(!checked)
    }
    Label {
        width: parent.width
        text: "Toque duas vezes com dois dedos para ampliar ou voltar ao normal. Arraste com dois dedos para mover."
        textStyle: "subtle"
    }
}
