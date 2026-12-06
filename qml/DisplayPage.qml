import QtQuick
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
}
