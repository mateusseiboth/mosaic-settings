import QtQuick
import QtCore
import Mosaic.Controls

SettingsPage {
    id: page
    title: "Sistema"
    header: "tela"

    Slider {
        visible: page.backend && page.backend.brightness >= 0
        width: parent.width
        header: "Brilho"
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

    // Shared with the shell (it re-reads the file every few seconds).
    Settings {
        id: shellPrefs
        location: StandardPaths.writableLocation(StandardPaths.ConfigLocation) + "/mosaic/shell.ini"
        category: "shell"
        property int screen_timeout: 60
    }
    QtObject { id: timeout; property int value: shellPrefs.screen_timeout; onValueChanged: if (value !== shellPrefs.screen_timeout) { shellPrefs.screen_timeout = value; shellPrefs.sync() } }

    Label { text: "Apagar a tela após"; textStyle: "subtle" }
    Repeater {
        model: [[30, "30 segundos"], [60, "1 minuto"], [120, "2 minutos"], [300, "5 minutos"], [0, "Nunca"]]
        delegate: RadioButton {
            required property var modelData
            width: parent.width
            text: modelData[1]
            group: timeout
            value: modelData[0]
        }
    }
}
