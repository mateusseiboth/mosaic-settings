import QtQuick
import Mosaic.Controls

// Quais ações rápidas aparecem na central de ações. Grava pela página de
// Notificações e ações (`owner`), que mantém a ordem.
SettingsPage {
    id: page
    title: "Notificações e ações"
    header: "ações rápidas"

    property var owner
    readonly property var current: owner ? owner.quickActions : []

    function setShown(id, shown) {
        const rest = current.filter(a => a !== id)
        owner.setQuickActions(shown ? rest.concat([id]) : rest)
    }

    Repeater {
        model: page.owner ? page.owner.catalog : []
        delegate: ToggleSwitch {
            required property var modelData
            width: parent.width
            header: modelData.label
            autoToggle: false
            checked: page.current.includes(modelData.id)
            onToggled: page.setShown(modelData.id, !checked)
        }
    }
}
