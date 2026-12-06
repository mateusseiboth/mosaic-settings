import QtQuick
import Mosaic.Controls

// Accent colour: the 20 classic colours as squares. The choice is shared
// with every app and the shell, and applies right away.
SettingsPage {
    id: page
    title: "Personalização"
    header: "cores"

    Label { text: "Tema de fundo: escuro"; textStyle: "subtle" }
    Label { text: "Escolha uma cor de destaque"; textStyle: "subtle" }

    Grid {
        id: grid
        columns: 4
        spacing: 8
        readonly property real cell: (parent.width - spacing * 3) / 4
        Repeater {
            model: Theme.accents
            delegate: Tilt {
                id: sw
                required property var modelData
                readonly property bool current: ("" + Theme.accent).toLowerCase() === modelData.color
                width: grid.cell
                height: grid.cell
                onClicked: Theme.setAccent(modelData.color)
                Rectangle {
                    anchors.fill: parent
                    color: sw.modelData.color
                    border.color: Theme.foreground
                    border.width: sw.current ? 3 : 0
                }
                Text {
                    anchors { left: parent.left; bottom: parent.bottom; margins: 6 }
                    text: sw.modelData.name
                    color: Theme.foreground
                    font.family: Theme.fontFamily
                    font.pixelSize: 12
                }
            }
        }
    }
}
