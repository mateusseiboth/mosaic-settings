import QtQuick
import Mosaic.Controls

// A category: the list of its pages, in big type, under the category name.
// Each item: { name, page, props } (props go to the page when it opens).
SettingsPage {
    id: cat
    property string category
    property var items: []
    title: "Configurações"
    header: category.toLowerCase()

    Repeater {
        model: cat.items
        delegate: Tilt {
            id: row
            required property var modelData
            width: parent.width
            height: 48
            onClicked: cat.stack.push(Qt.resolvedUrl(modelData.page),
                                      Object.assign({ backend: cat.backend }, modelData.props || {}))
            Text {
                anchors.verticalCenter: parent.verticalCenter
                width: parent.width
                elide: Text.ElideRight
                text: row.modelData.name
                color: Theme.foreground
                font.family: Theme.fontFamily
                font.pixelSize: Theme.fontMediumLarge
            }
        }
    }
}
