import QtQuick
import Mosaic.Controls

// Luz noturna: o shell deixa as cores da tela mais quentes, agora ou num
// horário. Tudo fica em shell.ini (night_light*).
SettingsPage {
    id: page
    title: "Sistema"
    header: "luz noturna"

    // "00:00", "00:30" … "23:30".
    readonly property var times: Array.from({ length: 48 }, (_, i) =>
        String(Math.floor(i / 2)).padStart(2, "0") + (i % 2 ? ":30" : ":00"))

    ConfigValue { id: enabledValue; backend: page.backend; key: "night_light"; fallback: "false" }
    ConfigValue { id: strength; backend: page.backend; key: "night_light_strength"; fallback: "50" }
    ConfigValue { id: schedule; backend: page.backend; key: "night_light_schedule"; fallback: "false" }
    ConfigValue { id: startTime; backend: page.backend; key: "night_light_start"; fallback: "21:00" }
    ConfigValue { id: endTime; backend: page.backend; key: "night_light_end"; fallback: "07:00" }

    ToggleSwitch {
        width: parent.width
        header: "Luz noturna"
        autoToggle: false
        checked: enabledValue.isOn
        onToggled: enabledValue.set(!checked)
    }
    Slider {
        width: parent.width
        header: "Intensidade"
        from: 10; to: 100; stepSize: 10
        value: parseInt(strength.value) || 50
        onMoved: strength.set(Math.round(value))
    }
    ToggleSwitch {
        width: parent.width
        header: "Agendar luz noturna"
        autoToggle: false
        checked: schedule.isOn
        onToggled: schedule.set(!checked)
    }
    ListPicker {
        width: parent.width
        enabled: schedule.isOn
        header: "Ligar"
        model: page.times
        autoSelect: false
        currentIndex: page.times.indexOf(startTime.value)
        onActivated: (i) => startTime.set(page.times[i])
    }
    ListPicker {
        width: parent.width
        enabled: schedule.isOn
        header: "Desligar"
        model: page.times
        autoSelect: false
        currentIndex: page.times.indexOf(endTime.value)
        onActivated: (i) => endTime.set(page.times[i])
    }
}
