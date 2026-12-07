import QtQuick
import Mosaic.Controls

// Hotspot móvel: compartilha a conexão pelo Wi-Fi (NetworkManager).
SettingsPage {
    id: page
    title: "Rede e sem fio"
    header: "hotspot móvel"

    readonly property var hotspot: backend ? JSON.parse(backend.hotspotJson) : ({})
    // Nome e senha editados nesta tela; valem na próxima vez que ligar.
    property string editedName
    property string editedPassword
    readonly property string networkName: editedName || hotspot.ssid || ""
    readonly property string password: editedPassword || hotspot.password || ""

    function isValidPassword(p) {
        return p.length === 0 || (p.length >= 8 && p.length <= 63)
    }

    function setSharing(on) {
        page.backend.setHotspot(on, page.networkName, page.password)
    }

    Component.onCompleted: if (backend) backend.loadHotspotPassword()

    Label {
        visible: !page.hotspot.available
        width: parent.width
        text: "Não disponível neste telefone."
        textStyle: "subtle"
    }

    ToggleSwitch {
        width: parent.width
        enabled: !!page.hotspot.available
        header: "Compartilhar minha conexão com a Internet"
        autoToggle: false
        checked: !!page.hotspot.active
        onToggled: page.setSharing(!checked)
    }

    Column {
        width: parent.width
        Label { text: "Nome da rede"; textStyle: "subtle" }
        Label { width: parent.width; text: page.networkName || "Escolhido pelo telefone" }
    }
    Column {
        width: parent.width
        Label { text: "Senha"; textStyle: "subtle" }
        Label { width: parent.width; text: page.password || "Escolhida pelo telefone" }
    }

    Button {
        text: "editar"
        onClicked: edit.show(page.networkName)
    }

    InputDialog {
        id: edit
        parent: page
        title: "Nome da rede"
        label: "Nome"
        onAccepted: (text) => {
            page.editedName = text.trim()
            edit.close()
            editPassword.show(page.password)
        }
    }

    InputDialog {
        id: editPassword
        parent: page
        title: "Senha"
        label: "Senha (8 caracteres ou mais)"
        onAccepted: (text) => {
            if (!page.isValidPassword(text)) {
                editPassword.hint = "Use de 8 a 63 caracteres."
                return
            }
            page.editedPassword = text
            editPassword.close()
            if (page.hotspot.active) page.setSharing(true)
        }
    }
}
