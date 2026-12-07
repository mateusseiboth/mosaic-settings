import QtQuick
import Mosaic.Controls

// Bloqueio de rotação, o mesmo da central de ações (shell.ini rotation_lock).
SettingsPage {
    id: page
    title: "Dispositivos"
    header: "rotação de tela"

    ConfigValue { id: rotationLock; backend: page.backend; key: "rotation_lock"; fallback: "false" }

    ToggleSwitch {
        width: parent.width
        header: "Bloqueio de rotação"
        autoToggle: false
        checked: rotationLock.isOn
        onToggled: rotationLock.set(!checked)
    }
}
