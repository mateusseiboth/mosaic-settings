import QtQuick
import Mosaic.Controls

// Economia de bateria: carga, tempo restante e a economia, que liga o
// perfil de energia do sistema (quando ele existe) e avisa o shell
// (shell.ini battery_saver, battery_saver_auto).
SettingsPage {
    id: page
    title: "Sistema"
    header: "economia de bateria"

    readonly property bool hasBattery: !!backend && backend.battery >= 0
    readonly property var power: backend ? JSON.parse(backend.powerJson) : ({})
    readonly property bool isSaverOn: power.saver_available ? !!power.saver : saver.isOn

    function formatDuration(s) {
        const h = Math.floor(s / 3600), m = Math.round((s % 3600) / 60)
        return h > 0 ? h + " h " + m + " min" : m + " min"
    }

    function setSaver(on) {
        saver.set(on)
        if (page.power.saver_available) page.backend.setPowerSaver(on)
    }

    ConfigValue { id: saver; backend: page.backend; key: "battery_saver"; fallback: "false" }
    ConfigValue { id: saverAuto; backend: page.backend; key: "battery_saver_auto"; fallback: "true" }

    Label {
        visible: !page.hasBattery
        width: parent.width
        text: "Este telefone não tem bateria."
        textStyle: "subtle"
    }

    Column {
        visible: page.hasBattery
        width: parent.width
        spacing: Theme.margin
        Label { text: "Bateria restante"; textStyle: "subtle" }
        Label { text: page.backend ? page.backend.battery + "%" : ""; textStyle: "extraLarge" }
        ProgressBar { width: parent.width; value: page.backend ? Math.max(0, page.backend.battery) / 100 : 0 }
        Label { text: page.backend && page.backend.charging ? "Carregando" : "Usando a bateria"; textStyle: "subtle" }
    }
    Column {
        visible: page.hasBattery && page.backend.batteryTime > 0
        Label { text: page.backend && page.backend.charging ? "Tempo até a carga completa" : "Tempo estimado restante"; textStyle: "subtle" }
        Label { text: page.backend ? page.formatDuration(page.backend.batteryTime) : "" }
    }

    ToggleSwitch {
        width: parent.width
        header: "Economia de bateria até a próxima carga"
        autoToggle: false
        checked: page.isSaverOn
        onToggled: page.setSaver(!checked)
    }
    CheckBox {
        width: parent.width
        text: "Ligar automaticamente abaixo de 20%"
        checked: saverAuto.isOn
        onCheckedChanged: saverAuto.set(checked)
    }
}
