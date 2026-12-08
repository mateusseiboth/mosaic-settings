import QtQuick
import Mosaic.Controls

// As conexões VPN salvas no NetworkManager, cada uma com liga/desliga.
SettingsPage {
    id: page
    title: "Rede e sem fio"
    header: "VPN"

    readonly property var vpns: backend ? JSON.parse(backend.vpnsJson) : []

    Label {
        visible: page.vpns.length === 0
        width: parent.width
        text: "Nenhuma conexão VPN."
        textStyle: "subtle"
    }

    Repeater {
        model: page.vpns
        delegate: ToggleSwitch {
            required property var modelData
            width: parent.width
            header: modelData.name
            onText: "Conectado"
            offText: "Desconectado"
            autoToggle: false
            checked: modelData.active
            onToggled: page.backend.setVpn(modelData.uuid, !checked)
        }
    }
}
