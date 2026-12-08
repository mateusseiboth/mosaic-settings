import QtQuick
import Mosaic.Controls

SettingsPage {
    id: page
    title: "Sistema"
    header: "tela"

    readonly property var power: backend ? JSON.parse(backend.powerJson) : ({})
    readonly property var timeouts: [
        { seconds: 30, text: "30 segundos" },
        { seconds: 60, text: "1 minuto" },
        { seconds: 120, text: "2 minutos" },
        { seconds: 180, text: "3 minutos" },
        { seconds: 240, text: "4 minutos" },
        { seconds: 300, text: "5 minutos" },
        { seconds: 0, text: "Nunca" },
    ]

    ConfigValue { id: autoBrightness; backend: page.backend; key: "auto_brightness"; fallback: "false" }
    ConfigValue { id: timeout; backend: page.backend; key: "screen_timeout"; fallback: "60" }
    ConfigValue { id: nightLight; backend: page.backend; key: "night_light"; fallback: "false" }

    ToggleSwitch {
        visible: !!page.power.light_sensor
        width: parent.width
        header: "Ajustar o brilho automaticamente"
        autoToggle: false
        checked: autoBrightness.isOn
        onToggled: autoBrightness.set(!checked)
    }
    Slider {
        visible: page.backend && page.backend.brightness >= 0
        width: parent.width
        header: "Nível de brilho"
        from: 0; to: 1
        value: page.backend ? Math.max(0, page.backend.brightness) : 0
        onMoved: page.backend.setBacklight(value)
    }
    Label {
        visible: !page.backend || page.backend.brightness < 0
        width: parent.width
        text: "O brilho desta tela não pode ser ajustado aqui."
        textStyle: "subtle"
    }

    ListPicker {
        width: parent.width
        header: "Tempo limite da tela"
        model: page.timeouts
        autoSelect: false
        currentIndex: page.timeouts.findIndex(t => String(t.seconds) === timeout.value)
        onActivated: (i) => timeout.set(page.timeouts[i].seconds)
    }

    ListItem {
        width: parent.width
        title: "Luz noturna"
        subtitle: nightLight.isOn ? "Ligado" : "Desligado"
        onClicked: page.stack.push(Qt.resolvedUrl("NightLightPage.qml"), { backend: page.backend })
    }
}
