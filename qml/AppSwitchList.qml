import QtQuick
import Mosaic.Controls

// Os apps instalados, cada um com liga/desliga, gravados em
// ~/.config/mosaic/<file>.ini, seção `section`, uma chave por app (o id do
// .desktop). App sem chave conta como ligado.
Column {
    id: list

    property var backend
    property string file
    property string section

    readonly property var apps: backend ? JSON.parse(backend.appsJson) : []

    spacing: Theme.margin

    Repeater {
        model: list.apps
        delegate: ToggleSwitch {
            id: row
            required property var modelData
            width: list.width
            header: modelData.name
            autoToggle: false
            checked: allowed.value !== "false"
            onToggled: allowed.set(!checked)

            ConfigValue {
                id: allowed
                backend: list.backend
                file: list.file
                section: list.section
                key: row.modelData.id
                fallback: "true"
            }
        }
    }
}
