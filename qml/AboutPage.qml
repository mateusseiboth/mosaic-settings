import QtQuick
import Mosaic.Controls

SettingsPage {
    id: page
    title: "Sistema"
    header: "sobre"
    readonly property var about: backend ? JSON.parse(backend.aboutJson) : ({})

    Label { text: "Informações do dispositivo"; textStyle: "mediumLarge" }

    Repeater {
        model: [
            ["Nome do telefone", page.about.hostname],
            ["Modelo", page.about.model],
            ["Sistema", page.about.os],
            ["Kernel", page.about.kernel],
            ["Processador", page.about.cpu],
            ["Memória RAM", page.about.memory],
            ["Armazenamento", page.about.storage],
            ["Versão do Mosaic", page.about.version],
        ]
        delegate: Column {
            required property var modelData
            width: parent.width
            visible: !!modelData[1]
            Label { text: modelData[0]; textStyle: "subtle" }
            Label { width: parent.width; text: modelData[1] || "" }
        }
    }

    Button {
        text: "editar nome"
        onClicked: rename.show(page.about.hostname)
    }

    InputDialog {
        id: rename
        parent: page
        title: "Nome do telefone"
        label: "Nome"
        onAccepted: (text) => {
            if (text.trim().length === 0) {
                rename.hint = "Digite um nome."
                return
            }
            page.backend.setDeviceName(text)
            rename.close()
        }
    }
}
