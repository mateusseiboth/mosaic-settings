import QtQuick
import Mosaic.Controls

// A settings page: small-caps section title, big lower-case header, and a
// scrolling column of content. When something the page asked for fails, a
// bar at the bottom says so for a few seconds.
Page {
    id: page

    property var backend
    property string title
    property string header
    default property alias pageContent: column.data
    // Extra space under the content (e.g. for an AppBar).
    property real bottomPadding: 0

    Rectangle { anchors.fill: parent; color: Theme.background }

    Label {
        id: titleLabel
        x: Theme.pageMargin
        y: Theme.margin
        text: page.title
        textStyle: "title"
    }
    Label {
        id: headerLabel
        x: Theme.pageMargin - 2
        anchors.top: titleLabel.bottom
        anchors.topMargin: -4
        width: page.width - Theme.pageMargin
        text: page.header
        textStyle: "huge"
        wrapMode: Text.NoWrap
        elide: Text.ElideRight
        visible: text.length > 0
    }

    Flickable {
        id: flick
        anchors {
            top: headerLabel.visible ? headerLabel.bottom : titleLabel.bottom
            topMargin: Theme.margin
            left: parent.left; right: parent.right; bottom: parent.bottom
        }
        contentHeight: column.height + Theme.pageMargin + page.bottomPadding
        clip: true

        Column {
            id: column
            x: Theme.pageMargin
            width: flick.width - Theme.pageMargin * 2
            spacing: Theme.margin * 1.6
        }
    }

    Rectangle {
        id: errorBar
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom; bottomMargin: page.bottomPadding }
        height: errorLabel.height + Theme.margin * 2
        z: 5
        color: Theme.chrome
        visible: errorLabel.text.length > 0

        Label {
            id: errorLabel
            x: Theme.pageMargin
            width: parent.width - Theme.pageMargin * 2
            anchors.verticalCenter: parent.verticalCenter
        }
        MouseArea { anchors.fill: parent; onClicked: errorLabel.text = "" }
        Timer { id: errorTimer; interval: 6000; onTriggered: errorLabel.text = "" }
    }

    Connections {
        target: page.backend ? page.backend : null
        ignoreUnknownSignals: true
        function onFailed(message) {
            errorLabel.text = message
            errorTimer.restart()
        }
    }
}
