import QtQuick
import Mosaic.Controls

SettingsPage {
    id: page
    title: "Sistema"
    header: "bateria"

    function duration(s) {
        if (s <= 0) return "—"
        const h = Math.floor(s / 3600), m = Math.round((s % 3600) / 60)
        return h > 0 ? h + " h " + m + " min" : m + " min"
    }

    Label { text: "Bateria restante"; textStyle: "subtle" }
    Label {
        text: page.backend && page.backend.battery >= 0 ? page.backend.battery + "%" : "sem bateria"
        textStyle: "extraLarge"
    }
    ProgressBar {
        width: parent.width
        value: page.backend ? Math.max(0, page.backend.battery) / 100 : 0
        visible: page.backend && page.backend.battery >= 0
    }
    Label {
        visible: page.backend && page.backend.battery >= 0
        text: page.backend && page.backend.charging ? "Carregando" : "Usando a bateria"
        textStyle: "subtle"
    }
    Column {
        visible: page.backend && page.backend.battery >= 0
        Label { text: page.backend && page.backend.charging ? "Tempo até a carga completa" : "Tempo estimado restante"; textStyle: "subtle" }
        Label { text: page.duration(page.backend ? page.backend.batteryTime : 0) }
    }
}
