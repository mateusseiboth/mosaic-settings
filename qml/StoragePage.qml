import QtQuick
import Mosaic.Controls

// Armazenamento: espaço do telefone e quanto ocupa cada pasta. As pastas
// são medidas quando a página abre.
SettingsPage {
    id: page
    title: "Sistema"
    header: "armazenamento"

    readonly property var storage: backend ? JSON.parse(backend.storageJson) : ({})
    readonly property var categories: storage.categories || []

    Component.onCompleted: if (backend) backend.scanStorage()

    Label { text: "Este telefone"; textStyle: "mediumLarge" }
    ProgressBar { width: parent.width; value: page.storage.total ? page.storage.used / page.storage.total : 0 }
    Label {
        width: parent.width
        text: (page.storage.used_label || "") + " usados de " + (page.storage.total_label || "")
        textStyle: "subtle"
    }
    Label { text: (page.storage.free_label || "") + " livres" }

    Label { text: "Uso de armazenamento"; textStyle: "mediumLarge" }
    Column {
        visible: !!page.storage.scanning && page.categories.length === 0
        width: parent.width
        spacing: Theme.margin
        Label { text: "Calculando…"; textStyle: "subtle" }
        ProgressBar { width: parent.width; indeterminate: true }
    }
    Repeater {
        model: page.categories
        delegate: Column {
            required property var modelData
            width: parent.width
            spacing: 4
            Item {
                width: parent.width
                height: nameLabel.height
                Label { id: nameLabel; text: modelData.name }
                Label { anchors.right: parent.right; text: modelData.label; textStyle: "subtle" }
            }
            ProgressBar { width: parent.width; value: modelData.fraction }
        }
    }
}
