import QtQuick
import Mosaic.Controls

// Texto tocável na cor de destaque, como "Adicionar ou remover ações rápidas".
Tilt {
    id: link

    property string text

    implicitWidth: label.implicitWidth
    implicitHeight: label.implicitHeight + 8
    opacity: enabled ? 1 : 0.4
    tiltEnabled: enabled

    Label {
        id: label
        width: link.width
        anchors.verticalCenter: parent.verticalCenter
        text: link.text
        textStyle: "accent"
    }
}
