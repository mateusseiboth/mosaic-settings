import QtQuick
import Mosaic.Controls

// Tela de bloqueio: plano de fundo (shell.ini lock_background) e o app que
// mostra o status detalhado (shell.ini lock_detailed_status, id do app).
SettingsPage {
    id: page
    title: "Personalização"
    header: "tela de bloqueio"

    readonly property var apps: [{ id: "", name: "Nenhum" }].concat(backend ? JSON.parse(backend.appsJson) : [])

    ConfigValue { id: background; backend: page.backend; key: "lock_background"; fallback: "" }
    ConfigValue { id: detailed; backend: page.backend; key: "lock_detailed_status"; fallback: "" }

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
}
