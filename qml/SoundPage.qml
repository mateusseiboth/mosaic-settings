import QtQuick
import Mosaic.Controls

SettingsPage {
    id: page
    title: "Personalização"
    header: "sons"

    Slider {
        visible: page.backend && page.backend.volume >= 0
        width: parent.width
        header: "Volume"
        from: 0; to: 100
        value: page.backend ? Math.max(0, page.backend.volume) : 0
        onMoved: page.backend.setVolumeLevel(value / 100)
    }
    ToggleSwitch {
        visible: page.backend && page.backend.volume >= 0
        width: parent.width
        header: "Silencioso"
        autoToggle: false
        checked: page.backend && page.backend.muted
        onToggled: page.backend.setMute(!checked)
    }
    Label {
        visible: !page.backend || page.backend.volume < 0
        width: parent.width
        text: "Nenhuma saída de áudio encontrada."
        textStyle: "subtle"
    }
}
