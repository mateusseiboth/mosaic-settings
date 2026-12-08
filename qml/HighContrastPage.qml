import QtQuick
import Mosaic.Controls

// Alto contraste: preto e branco puros, bordas nos controles. Vale para os
// apps do Mosaic (theme.ini high_contrast) e os de desktop (gsettings).
SettingsPage {
    id: page
    title: "Facilidade de acesso"
    header: "alto contraste"

    ConfigValue { id: contrast; backend: page.backend; file: "theme"; key: "high_contrast"; fallback: "false" }

    ToggleSwitch {
        width: parent.width
        header: "Alto contraste"
        autoToggle: false
        checked: contrast.isOn
        onToggled: {
            contrast.set(!checked)
            page.backend.setHighContrast(contrast.isOn)
        }
    }
    Label {
        width: parent.width
        text: "Deixa textos e bordas mais fáceis de ver."
        textStyle: "subtle"
    }
}
