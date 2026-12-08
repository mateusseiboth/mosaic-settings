import QtQuick
import Mosaic.Controls

// Para desenvolvedores: acesso remoto pelo SSH (o serviço do systemd) e os
// endereços para conectar.
SettingsPage {
    id: page
    title: "Atualização e segurança"
    header: "para desenvolvedores"

    readonly property var developer: backend ? JSON.parse(backend.developerJson) : ({})
    readonly property var addresses: developer.addresses || []

    Label {
        visible: !page.developer.ssh_available
        width: parent.width
        text: "Não disponível neste telefone."
        textStyle: "subtle"
    }

    ToggleSwitch {
        width: parent.width
        enabled: !!page.developer.ssh_available
        header: "Acesso remoto (SSH)"
        autoToggle: false
        checked: !!page.developer.ssh_active
        onToggled: page.backend.setSsh(!checked)
    }

    Column {
        visible: !!page.developer.ssh_active && page.addresses.length > 0
        width: parent.width
        Label { text: "Conecte usando"; textStyle: "subtle" }
        Repeater {
            model: page.addresses
            delegate: Label {
                required property string modelData
                width: parent.width
                text: modelData
            }
        }
    }
}
