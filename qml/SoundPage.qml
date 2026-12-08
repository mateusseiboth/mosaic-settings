import QtQuick
import Mosaic.Controls

// Sons: volume e silencioso (WirePlumber), toque e som de notificação
// (caminho do arquivo em shell.ini ringtone / notification_sound, "" para
// nenhum) e sons do sistema.
SettingsPage {
    id: page
    title: "Personalização"
    header: "sons"

    readonly property var sounds: [{ path: "", name: "Nenhum" }].concat(backend ? JSON.parse(backend.sounds()) : [])

    function pick(config, i) {
        const sound = page.sounds[i]
        config.set(sound.path)
        if (sound.path.length > 0) page.backend.playSound(sound.path)
    }

    ConfigValue { id: ringtone; backend: page.backend; key: "ringtone"; fallback: "" }
    ConfigValue { id: notificationSound; backend: page.backend; key: "notification_sound"; fallback: "" }
    ConfigValue { id: keyboardSound; backend: page.backend; key: "keyboard_sound"; fallback: "true" }
    ConfigValue { id: lockSound; backend: page.backend; key: "lock_sound"; fallback: "true" }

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

    ListPicker {
        width: parent.width
        header: "Toque"
        model: page.sounds
        textRole: "name"
        autoSelect: false
        currentIndex: Math.max(0, page.sounds.findIndex(s => s.path === ringtone.value))
        onActivated: (i) => page.pick(ringtone, i)
    }
    ListPicker {
        width: parent.width
        header: "Notificação"
        model: page.sounds
        textRole: "name"
        autoSelect: false
        currentIndex: Math.max(0, page.sounds.findIndex(s => s.path === notificationSound.value))
        onActivated: (i) => page.pick(notificationSound, i)
    }

    Label { text: "Sons do sistema"; textStyle: "mediumLarge" }
    CheckBox {
        width: parent.width
        text: "Teclado"
        checked: keyboardSound.isOn
        onCheckedChanged: keyboardSound.set(checked)
    }
    CheckBox {
        width: parent.width
        text: "Bloquear e desbloquear"
        checked: lockSound.isOn
        onCheckedChanged: lockSound.set(checked)
    }
}
