import QtQuick
import Mosaic.Controls

// Início: plano de fundo atrás dos blocos (shell.ini start_background) e
// "mostrar mais blocos" (shell.ini start_columns, em colunas de blocos
// pequenos: 4 normal, 6 com mais blocos).
SettingsPage {
    id: page
    title: "Personalização"
    header: "início"

    ConfigValue { id: background; backend: page.backend; key: "start_background"; fallback: "" }
    ConfigValue { id: startColumns; backend: page.backend; key: "start_columns"; fallback: "4" }

    BackgroundPicker {
        width: parent.width
        host: page
        config: background
    }

    ToggleSwitch {
        width: parent.width
        header: "Mostrar mais blocos"
        autoToggle: false
        checked: startColumns.value === "6"
        onToggled: startColumns.set(checked ? 4 : 6)
    }
}
