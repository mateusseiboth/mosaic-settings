import QtQuick
import Mosaic.Controls

// Sua conta: o usuário deste telefone, com nome e foto (AccountsService).
SettingsPage {
    id: page
    title: "Contas"
    header: "sua conta"

    readonly property var account: backend ? JSON.parse(backend.accountJson) : ({})

    Rectangle {
        width: 120
        height: 120
        color: Theme.accent
        Icon {
            anchors.centerIn: parent
            visible: !page.account.picture
            name: "person"
            size: 64
            color: "#ffffff"
        }
        Image {
            anchors.fill: parent
            visible: !!page.account.picture
            source: page.account.picture ? "file://" + page.account.picture.split("/").map(encodeURIComponent).join("/") : ""
            sourceSize: Qt.size(240, 240)
            fillMode: Image.PreserveAspectCrop
            cache: false
        }
    }

    Column {
        width: parent.width
        Label { width: parent.width; text: page.account.name || page.account.user || ""; textStyle: "large" }
        Label { width: parent.width; text: page.account.user || ""; textStyle: "subtle" }
    }

    Link {
        width: parent.width
        text: "Escolher uma foto"
        onClicked: page.stack.push(Qt.resolvedUrl("ImagePickerPage.qml"), {
            backend: page.backend,
            pick: path => page.backend.setAccountPicture(path)
        })
    }
    Link {
        width: parent.width
        text: "Alterar o nome"
        onClicked: rename.show(page.account.name)
    }

    InputDialog {
        id: rename
        parent: page
        title: "Seu nome"
        label: "Nome"
        onAccepted: (text) => {
            if (text.trim().length === 0) {
                rename.hint = "Digite um nome."
                return
            }
            page.backend.setRealName(text)
            rename.close()
        }
    }
}
