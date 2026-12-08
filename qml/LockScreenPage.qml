import QtQuick
import Mosaic.Controls

// Tela de bloqueio: plano de fundo (shell.ini lock_background), o app que
// mostra o status detalhado (shell.ini lock_detailed_status, id do app) e a
// tela de relance (shell.ini glance: um relógio discreto com a tela apagada).
SettingsPage {
    id: page
    title: "Personalização"
    header: "tela de bloqueio"

    readonly property var apps: [{ id: "", name: "Nenhum" }].concat(backend ? JSON.parse(backend.appsJson) : [])

    ConfigValue { id: background; backend: page.backend; key: "lock_background"; fallback: "" }
    ConfigValue { id: detailed; backend: page.backend; key: "lock_detailed_status"; fallback: "" }
    ConfigValue { id: glance; backend: page.backend; key: "glance"; fallback: "false" }

    BackgroundPicker {
        width: parent.width
        host: page
        config: background
    }

    ListPicker {
        width: parent.width
        header: "Escolha um app para mostrar o status detalhado"
        fullModeHeader: "Status detalhado"
        model: page.apps
        textRole: "name"
        autoSelect: false
        currentIndex: Math.max(0, page.apps.findIndex(a => a.id === detailed.value))
        onActivated: (i) => detailed.set(page.apps[i].id)
    }

    ToggleSwitch {
        width: parent.width
        header: "Tela de relance"
        autoToggle: false
        checked: glance.isOn
        onToggled: glance.set(!checked)
    }
    Label {
        width: parent.width
        text: "Mostra a hora com a tela apagada. Toque duas vezes para acordar o telefone."
        textStyle: "subtle"
    }
}
