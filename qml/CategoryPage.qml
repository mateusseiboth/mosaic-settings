import QtQuick
import Mosaic.Controls

// A category: the list of its pages.
SettingsPage {
    id: cat
    property string category: "Sistema"
    property var items: [["Tela", "DisplayPage.qml"], ["Bateria", "BatteryPage.qml"],
                         ["Armazenamento", "StoragePage.qml"], ["Sobre", "AboutPage.qml"]]
    title: "Configurações"
    header: category.toLowerCase()

    Repeater {
        model: cat.items
        delegate: Tilt {
            id: row
            required property var modelData
            width: parent.width
            height: 48
            onClicked: cat.stack.push(Qt.resolvedUrl(modelData[1]), { backend: cat.backend })
            Text {
                anchors.verticalCenter: parent.verticalCenter
                text: row.modelData[0]
                color: Theme.foreground
                font.family: Theme.fontFamily
                font.pixelSize: Theme.fontMediumLarge
            }
        }
    }
}
