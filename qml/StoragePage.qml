import QtQuick
import Mosaic.Controls

SettingsPage {
    id: page
    title: "Sistema"
    header: "armazenamento"
    readonly property var about: backend ? JSON.parse(backend.aboutJson) : ({})
    readonly property real used: (about.storage_total_gb || 0) - (about.storage_free_gb || 0)

    Label { text: "Este telefone"; textStyle: "mediumLarge" }
    ProgressBar { width: parent.width; value: page.about.storage_total_gb ? page.used / page.about.storage_total_gb : 0 }
    Label {
        text: page.used.toFixed(1) + " GB usados de " + (page.about.storage_total_gb || 0).toFixed(1) + " GB"
        textStyle: "subtle"
    }
    Label { text: (page.about.storage_free_gb || 0).toFixed(1) + " GB livres" }
}
