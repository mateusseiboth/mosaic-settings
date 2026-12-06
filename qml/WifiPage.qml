import QtQuick
import Mosaic.Controls

SettingsPage {
    id: page
    title: "Rede e sem fio"
    header: "wi-fi"
    bottomPadding: 70

    readonly property var networks: backend ? JSON.parse(backend.networksJson) : []
    property var pending: null     // network waiting for a password

    Component.onCompleted: if (backend) backend.scan()

    ToggleSwitch {
        width: parent.width
        header: "Rede Wi-Fi"
        autoToggle: false
        checked: page.backend && page.backend.wifiEnabled
        onToggled: page.backend.setWifi(!checked)
    }

    Label {
        visible: page.backend && page.backend.wifiEnabled
        text: page.networks.length ? "Redes disponíveis" : "Procurando redes…"
        textStyle: "subtle"
    }

    Repeater {
        model: page.backend && page.backend.wifiEnabled ? page.networks : []
        delegate: ListItem {
            required property var modelData
            width: parent.width
            title: modelData.ssid
            subtitle: modelData.active ? "Conectado"
                    : (modelData.secured ? "Protegida" : "Aberta") + (modelData.saved ? ", salva" : "")
            subtitleAccent: modelData.active
            trailing: Row {
                spacing: 2
                Repeater {
                    model: 4
                    Rectangle {
                        required property int index
                        width: 4
                        height: 5 + index * 4
                        anchors.bottom: parent.bottom
                        color: index < Math.ceil(modelData.strength / 25) ? Theme.foreground : "#4dffffff"
                    }
                }
            }
            onClicked: {
                if (modelData.active) return
                if (modelData.secured && !modelData.saved) {
                    page.pending = modelData
                    password.text = ""
                    ask.show()
                } else {
                    page.backend.connectWifi(modelData.ssid, "", modelData.path)
                }
            }
        }
    }

    Label {
        id: error
        width: parent.width
        color: Theme.error
        visible: text.length > 0
    }
    Connections {
        target: page.backend
        function onFailed(message) { error.text = "Não foi possível: " + message }
    }

    AppBar {
        parent: page
        buttons: [ AppBarButton { icon: "arrow_sync"; text: "atualizar"; onClicked: page.backend.scan() } ]
    }

    // Password prompt, docked at the top like a message box.
    Item {
        id: ask
        parent: page
        anchors.fill: parent
        z: 50
        visible: false
        function show() { visible = true; password.forceActiveFocus() }
        Rectangle { anchors.fill: parent; color: "#99000000"; MouseArea { anchors.fill: parent; onClicked: ask.visible = false } }
        Rectangle {
            width: parent.width
            height: col.height + Theme.pageMargin * 2
            color: Theme.chrome
            MouseArea { anchors.fill: parent }
            Column {
                id: col
                x: Theme.pageMargin; y: Theme.pageMargin
                width: parent.width - Theme.pageMargin * 2
                spacing: Theme.margin * 1.5
                Label { text: page.pending ? page.pending.ssid : ""; textStyle: "large" }
                TextBox { id: password; width: parent.width; header: "Senha"; echoMode: TextInput.Password }
                Row {
                    spacing: Theme.margin
                    Button {
                        width: (col.width - Theme.margin) / 2
                        text: "conectar"
                        onClicked: {
                            page.backend.connectWifi(page.pending.ssid, password.text, page.pending.path)
                            ask.visible = false
                        }
                    }
                    Button { width: (col.width - Theme.margin) / 2; text: "cancelar"; onClicked: ask.visible = false }
                }
            }
        }
    }
}
