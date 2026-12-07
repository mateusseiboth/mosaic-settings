import QtQuick
import Mosaic.Controls

// Uso de dados por tipo de rede, desde que o telefone foi ligado
// (contadores do kernel).
SettingsPage {
    id: page
    title: "Rede e sem fio"
    header: "uso de dados"

    readonly property var usage: backend ? JSON.parse(backend.dataUsageJson) : []
    readonly property real largest: Math.max(1, ...usage.map(u => u.bytes))

    Label { text: "Desde que o telefone foi ligado"; textStyle: "subtle" }

    Label {
        visible: page.usage.length === 0
        width: parent.width
        text: "Nenhum dado usado."
    }

    Repeater {
        model: page.usage
        delegate: Column {
            required property var modelData
            width: parent.width
            spacing: 4
            Item {
                width: parent.width
                height: kindLabel.height
                Label { id: kindLabel; text: modelData.name; textStyle: "mediumLarge" }
                Label { anchors.right: parent.right; anchors.verticalCenter: kindLabel.verticalCenter; text: modelData.label; textStyle: "subtle" }
            }
            ProgressBar { width: parent.width; value: modelData.bytes / page.largest }
        }
    }
}
