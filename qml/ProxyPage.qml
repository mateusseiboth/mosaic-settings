import QtQuick
import Mosaic.Controls

// Proxy: um servidor para HTTP e HTTPS, gravado no gsettings, que os apps
// de desktop (navegador, GTK) seguem.
SettingsPage {
    id: page
    title: "Rede e sem fio"
    header: "proxy"

    property var proxy: ({ on: false, host: "", port: 0 })
    function reload() { if (backend) proxy = JSON.parse(backend.proxy()) }
    onBackendChanged: reload()

    readonly property int port: parseInt(portBox.text) || 0
    readonly property bool canSave: hostBox.text.trim().length > 0 && !/\s/.test(hostBox.text.trim())
        && port > 0 && port <= 65535

    function save(on) {
        backend.setProxy(on, hostBox.text.trim(), page.port)
        proxy = { on: on, host: hostBox.text.trim(), port: page.port }
    }

    ToggleSwitch {
        width: parent.width
        header: "Usar um servidor proxy"
        autoToggle: false
        checked: !!page.proxy.on
        enabled: checked || page.canSave
        onToggled: page.save(!checked)
    }

    TextBox {
        id: hostBox
        width: parent.width
        header: "Endereço"
        text: page.proxy.host || ""
        inputMethodHints: Qt.ImhUrlCharactersOnly | Qt.ImhNoAutoUppercase
    }
    TextBox {
        id: portBox
        width: parent.width / 2
        header: "Porta"
        text: page.proxy.port > 0 ? String(page.proxy.port) : ""
        inputMethodHints: Qt.ImhDigitsOnly
    }
    Label {
        width: parent.width
        visible: !page.canSave && (hostBox.text.length > 0 || portBox.text.length > 0)
        text: "Informe o endereço e uma porta de 1 a 65535."
        textStyle: "subtle"
    }
    Button {
        text: "salvar"
        visible: !!page.proxy.on
        enabled: page.canSave
        onClicked: page.save(true)
    }
}
