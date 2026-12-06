import QtQuick
import Mosaic.Controls

SettingsPage {
    id: page
    title: "Dispositivos"
    header: "bluetooth"
    readonly property var devices: backend ? JSON.parse(backend.btDevicesJson) : []

    Label {
        visible: page.backend && !page.backend.btAvailable
        width: parent.width
        text: "Nenhum adaptador Bluetooth encontrado."
        textStyle: "subtle"
    }
    ToggleSwitch {
        visible: page.backend && page.backend.btAvailable
        width: parent.width
        header: "Status"
        autoToggle: false
        checked: page.backend && page.backend.btEnabled
        onToggled: page.backend.setBluetooth(!checked)
    }
    Label {
        visible: page.backend && page.backend.btEnabled
        text: page.devices.length ? "Dispositivos emparelhados" : "Nenhum dispositivo emparelhado"
        textStyle: "subtle"
    }
    Repeater {
        model: page.backend && page.backend.btEnabled ? page.devices : []
        delegate: ListItem {
            required property var modelData
            width: parent.width
            title: modelData.name
            subtitle: modelData.connected ? "Conectado" : "Toque para conectar"
            subtitleAccent: modelData.connected
            onClicked: page.backend.btConnect(modelData.path, !modelData.connected)
        }
    }
}
