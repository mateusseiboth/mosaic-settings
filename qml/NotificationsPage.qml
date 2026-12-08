import QtQuick
import Mosaic.Controls

// Notificações e ações: a ordem das ações rápidas da central de ações
// (shell.ini quick_actions), notificações na tela de bloqueio e quais apps
// podem notificar (notifications.ini, seção [apps]).
SettingsPage {
    id: page
    title: "Sistema"
    header: "notificações e ações"

    // As ações que a central de ações conhece, com os nomes que ela mostra.
    readonly property var catalog: [
        { id: "wifi", icon: "wifi", label: "Wi-Fi" },
        { id: "bluetooth", icon: "bluetooth", label: "Bluetooth" },
        { id: "airplane", icon: "airplane", label: "Modo avião" },
        { id: "rotation", icon: "arrow_rotate_clockwise", label: "Bloq. rotação" },
        { id: "mute", icon: "speaker_mute", label: "Silencioso" },
        { id: "camera", icon: "camera", label: "Câmera" },
        { id: "flashlight", icon: "flashlight", label: "Lanterna" },
        { id: "cellular", icon: "cellular", label: "Dados celulares" },
        { id: "quiet", icon: "alert", label: "Não perturbe" },
        { id: "location", icon: "location", label: "Localização" },
        { id: "hotspot", icon: "hotspot", label: "Hotspot" },
        { id: "battery_saver", icon: "battery_10", label: "Econ. bateria" },
        { id: "settings", icon: "settings", label: "Configurações" },
        { id: "lock", icon: "lock_closed", label: "Bloquear" },
    ]

    readonly property var quickActions: quick.list

    function setQuickActions(ids) {
        quick.set(ids.join(","))
    }

    ConfigValue {
        id: quick
        backend: page.backend
        key: "quick_actions"
        fallback: page.catalog.map(a => a.id).join(",")
        onListChanged: grid.order = list
    }
    ConfigValue { id: lockNotifications; backend: page.backend; key: "lock_notifications"; fallback: "true" }

    Label { text: "Ações rápidas"; textStyle: "mediumLarge" }
    Label {
        width: parent.width
        text: "Pressione, segure e arraste para reorganizar as ações rápidas. Elas aparecem na central de ações."
        textStyle: "subtle"
    }
    QuickActionsGrid {
        id: grid
        width: parent.width
        catalog: page.catalog
        order: quick.list
        onReordered: (ids) => page.setQuickActions(ids)
    }
    Link {
        width: parent.width
        text: "Adicionar ou remover ações rápidas"
        onClicked: page.stack.push(Qt.resolvedUrl("QuickActionsPage.qml"), { backend: page.backend, owner: page })
    }

    Label { text: "Notificações"; textStyle: "mediumLarge" }
    ToggleSwitch {
        width: parent.width
        header: "Mostrar notificações na tela de bloqueio"
        autoToggle: false
        checked: lockNotifications.isOn
        onToggled: lockNotifications.set(!checked)
    }

    Label { width: parent.width; text: "Mostrar notificações destes remetentes"; textStyle: "mediumLarge" }
    AppSwitchList {
        width: parent.width
        backend: page.backend
        file: "notifications"
        section: "apps"
    }
}
