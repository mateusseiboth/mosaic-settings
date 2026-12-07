import QtQuick
import Mosaic.Controls

// Celular e SIM: dados móveis (NetworkManager), roaming da conexão de
// dados e a velocidade mais alta que o modem pode usar (ModemManager).
SettingsPage {
    id: page
    title: "Rede e sem fio"
    header: "celular e SIM"

    readonly property var cellular: backend ? JSON.parse(backend.cellularJson) : ({})
    readonly property var generations: cellular.generations || []
    readonly property var roamingOptions: ["Não usar roaming", "Usar roaming"]

    Label {
        visible: !page.cellular.available
        width: parent.width
        text: "Não disponível neste telefone."
        textStyle: "subtle"
    }

    ToggleSwitch {
        width: parent.width
        enabled: !!page.cellular.available
        header: "Conexão de dados"
        autoToggle: false
        checked: !!page.backend && page.backend.wwanEnabled
        onToggled: page.backend.setMobileData(!checked)
    }

    ListPicker {
        width: parent.width
        enabled: !!page.cellular.has_connection
        header: "Opções de roaming de dados"
        model: page.roamingOptions
        autoSelect: false
        currentIndex: page.cellular.roaming_allowed ? 1 : 0
        onActivated: (i) => page.backend.setRoaming(i === 1)
    }

    ListPicker {
        visible: page.generations.length > 1
        width: parent.width
        header: "Velocidade de conexão mais alta"
        model: page.generations.map(g => g + "G")
        autoSelect: false
        currentIndex: page.generations.indexOf(page.cellular.generation)
        onActivated: (i) => page.backend.setNetworkMode(page.generations[i])
    }

    Column {
        visible: !!page.cellular.available
        width: parent.width
        spacing: Theme.margin
        Label { text: "SIM"; textStyle: "mediumLarge" }
        Repeater {
            model: [
                ["Status", page.cellular.status],
                ["Operadora", page.cellular.operator],
                ["Número de telefone", page.cellular.number],
            ]
            delegate: Column {
                required property var modelData
                width: parent.width
                visible: !!modelData[1]
                Label { text: modelData[0]; textStyle: "subtle" }
                Label { width: parent.width; text: modelData[1] || "" }
            }
        }
    }
}
