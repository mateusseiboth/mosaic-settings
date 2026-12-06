import QtQuick
import Mosaic.Controls

SettingsPage {
    id: page
    title: "Hora e idioma"
    header: "data e hora"
    property date now: new Date()
    Timer { interval: 1000; running: true; repeat: true; onTriggered: page.now = new Date() }

    Label { text: Qt.formatTime(page.now, "HH:mm"); textStyle: "extraLarge" }
    Label { text: page.now.toLocaleDateString(Qt.locale(), "dddd, d 'de' MMMM 'de' yyyy"); textStyle: "subtle" }
    ToggleSwitch {
        width: parent.width
        header: "Definir automaticamente"
        autoToggle: false
        checked: page.backend && page.backend.ntp
        onToggled: page.backend.setAutoTime(!checked)
    }
    Column {
        Label { text: "Fuso horário"; textStyle: "subtle" }
        Label { text: page.backend ? page.backend.timezone : "" }
    }
}
