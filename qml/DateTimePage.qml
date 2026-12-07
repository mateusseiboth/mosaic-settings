import QtQuick
import Mosaic.Controls

// Data e hora: hora automática e fuso (timedated), relógio de 24 horas
// (shell.ini clock_24h).
SettingsPage {
    id: page
    title: "Hora e idioma"
    header: "data e hora"

    property date now: new Date()
    readonly property var zones: backend ? JSON.parse(backend.timezones()) : []

    Timer { interval: 1000; running: true; repeat: true; onTriggered: page.now = new Date() }

    ConfigValue { id: clock24; backend: page.backend; key: "clock_24h"; fallback: "true" }

    Label { text: Qt.formatTime(page.now, clock24.isOn ? "HH:mm" : "h:mm AP"); textStyle: "extraLarge" }
    Label { text: page.now.toLocaleDateString(Qt.locale(), "dddd, d 'de' MMMM 'de' yyyy"); textStyle: "subtle" }

    ToggleSwitch {
        width: parent.width
        header: "Definir automaticamente"
        autoToggle: false
        checked: page.backend && page.backend.ntp
        onToggled: page.backend.setAutoTime(!checked)
    }

    ListPicker {
        width: parent.width
        header: "Fuso horário"
        model: page.zones
        textRole: "name"
        autoSelect: false
        placeholder: page.backend ? page.backend.timezone : ""
        currentIndex: page.backend ? page.zones.findIndex(z => z.code === page.backend.timezone) : -1
        onActivated: (i) => page.backend.setTimezoneId(page.zones[i].code)
    }

    ToggleSwitch {
        width: parent.width
        header: "Relógio de 24 horas"
        autoToggle: false
        checked: clock24.isOn
        onToggled: clock24.set(!checked)
    }
}
