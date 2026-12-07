import QtQuick
import Mosaic.Controls

// Escolher uma foto da pasta Imagens. Quem abre passa `pick(path)`, chamado
// com a foto tocada antes de a página fechar.
SettingsPage {
    id: page
    title: "Escolher uma foto"
    header: "imagens"

    property var pick: null
    readonly property var pictures: backend ? JSON.parse(backend.pictures()) : []

    function fileUrl(path) {
        return "file://" + path.split("/").map(encodeURIComponent).join("/")
    }

    Label {
        visible: page.pictures.length === 0
        width: parent.width
        text: "Nenhuma foto na pasta Imagens."
        textStyle: "subtle"
    }

    Grid {
        id: grid
        width: parent.width
        columns: 3
        spacing: 6
        readonly property real cell: (width - spacing * 2) / 3

        Repeater {
            model: page.pictures
            delegate: Tilt {
                id: thumb
                required property string modelData
                width: grid.cell
                height: grid.cell
                onClicked: {
                    if (page.pick) page.pick(modelData)
                    page.stack.pop()
                }
                Rectangle { anchors.fill: parent; color: Theme.chrome }
                Image {
                    anchors.fill: parent
                    source: page.fileUrl(thumb.modelData)
                    sourceSize: Qt.size(grid.cell * 2, grid.cell * 2)
                    fillMode: Image.PreserveAspectCrop
                    asynchronous: true
                    clip: true
                }
            }
        }
    }
}
