import QtQuick
import Mosaic.Controls

SettingsPage {
    id: page
    title: "Sistema"
    header: "sobre"
    readonly property var about: backend ? JSON.parse(backend.aboutJson) : ({})

    Repeater {
        model: [
            ["Nome do telefone", page.about.hostname],
            ["Modelo", page.about.model],
            ["Sistema", page.about.os],
            ["Kernel", page.about.kernel],
            ["Processador", page.about.cpu],
            ["Memória", page.about.memory_gb ? page.about.memory_gb + " GB" : ""],
            ["Armazenamento", page.about.storage_total_gb ? page.about.storage_total_gb + " GB" : ""],
            ["Interface", "Mosaic 0.1"],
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
