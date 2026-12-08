import QtQuick
import Mosaic.Controls

// Narrador: o leitor de tela (Orca) fala o que está na tela.
SettingsPage {
    id: page
    title: "Facilidade de acesso"
    header: "narrador"

    readonly property bool installed: backend ? backend.hasScreenReader() : false
    ConfigValue { id: narrator; backend: page.backend; key: "narrator"; fallback: "false" }

    ToggleSwitch {
        width: parent.width
        header: "Narrador"
        enabled: page.installed
        autoToggle: false
        checked: narrator.isOn && page.installed
        onToggled: {
            narrator.set(!checked)
            page.backend.setScreenReader(narrator.isOn)
        }
    }
    Label {
        width: parent.width
        visible: !page.installed
        text: "Para usar o Narrador, instale o leitor de tela Orca."
        textStyle: "subtle"
    }
    Label {
        width: parent.width
        visible: page.installed
        text: "Toque em um item para ouvir o que ele é. Toque duas vezes para ativá-lo."
        textStyle: "subtle"
    }
}
