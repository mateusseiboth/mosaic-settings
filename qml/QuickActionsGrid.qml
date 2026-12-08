import QtQuick
import Mosaic.Controls

// As ações rápidas em grade, como em Notificações e ações do 10 Mobile:
// tocar, segurar e arrastar para mudar a ordem. `order` são os ids na
// ordem atual; `catalog` dá o ícone e o nome de cada id. Ao soltar,
// `reordered(order)` traz a ordem nova.
Item {
    id: grid

    property var order: []
    property var catalog: []
    property int columns: 4
    property real spacing: 8
    property string dragging: ""

    signal reordered(var order)

    readonly property real cell: (width - spacing * (columns - 1)) / columns
    // Os mesmos ids de `order` em ordem fixa: os blocos só são recriados
    // quando uma ação entra ou sai, nunca no meio de um arrasto.
    property var members: []
    function syncMembers() {
        const sorted = order.slice().sort()
        if (JSON.stringify(sorted) !== JSON.stringify(members)) members = sorted
    }
    onOrderChanged: syncMembers()
    Component.onCompleted: syncMembers()

    implicitWidth: 400
    implicitHeight: Math.max(1, Math.ceil(order.length / columns)) * (cell + spacing) - spacing

    function infoOf(id) {
        return catalog.find(a => a.id === id) || ({ id: id, icon: "", label: id })
    }
    function cellX(slot) { return (slot % columns) * (cell + spacing) }
    function cellY(slot) { return Math.floor(slot / columns) * (cell + spacing) }
    function slotAt(x, y) {
        const column = Math.max(0, Math.min(columns - 1, Math.floor(x / (cell + spacing))))
        const row = Math.max(0, Math.floor(y / (cell + spacing)))
        return Math.min(order.length - 1, row * columns + column)
    }
    function moveTo(id, slot) {
        const from = order.indexOf(id)
        if (from < 0 || from === slot) return
        const next = order.slice()
        next.splice(from, 1)
        next.splice(slot, 0, id)
        order = next
    }

    Repeater {
        model: grid.members
        delegate: Item {
            id: tile
            required property string modelData
            readonly property var info: grid.infoOf(modelData)
            readonly property int slot: grid.order.indexOf(modelData)
            readonly property bool isDragged: grid.dragging === modelData
            property real dragX: 0
            property real dragY: 0

            width: grid.cell
            height: grid.cell
            x: isDragged ? dragX : grid.cellX(slot)
            y: isDragged ? dragY : grid.cellY(slot)
            z: isDragged ? 10 : 1
            scale: isDragged ? 1.08 : 1
            Behavior on x { enabled: !tile.isDragged; NumberAnimation { duration: Theme.durationNormal; easing.type: Easing.OutCubic } }
            Behavior on y { enabled: !tile.isDragged; NumberAnimation { duration: Theme.durationNormal; easing.type: Easing.OutCubic } }
            Behavior on scale { NumberAnimation { duration: Theme.durationFast } }

            Rectangle {
                anchors.fill: parent
                color: Theme.accent
                opacity: tile.isDragged ? 0.85 : 1
            }
            Icon {
                x: 8; y: 8
                name: tile.info.icon
                size: 24
                color: "#ffffff"
            }
            Text {
                anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: 6 }
                text: tile.info.label
                elide: Text.ElideRight
                color: "#ffffff"
                font.family: Theme.fontFamily
                font.pixelSize: 12
            }

            MouseArea {
                id: area
                anchors.fill: parent
                pressAndHoldInterval: 400
                property point grab

                function finish() {
                    preventStealing = false
                    if (!tile.isDragged) return
                    grid.dragging = ""
                    grid.reordered(grid.order)
                }

                onPressAndHold: (m) => {
                    grab = Qt.point(m.x, m.y)
                    tile.dragX = tile.x
                    tile.dragY = tile.y
                    preventStealing = true
                    grid.dragging = tile.modelData
                }
                onPositionChanged: (m) => {
                    if (!tile.isDragged) return
                    const p = mapToItem(grid, m.x, m.y)
                    tile.dragX = p.x - grab.x
                    tile.dragY = p.y - grab.y
                    grid.moveTo(tile.modelData, grid.slotAt(p.x, p.y))
                }
                onReleased: finish()
                onCanceled: finish()
            }
        }
    }
}
