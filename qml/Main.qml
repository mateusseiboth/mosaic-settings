import QtQuick
import QtQuick.Window
import Mosaic.Controls
import Mosaic.Settings

Window {
    id: win
    width: 432
    height: 960
    visible: true
    visibility: Qt.platform.pluginName === "eglfs" ? Window.FullScreen : Window.Windowed
    color: Theme.background
    title: "Configurações"

    Backend { id: backend }

    PageStack {
        id: stack
        anchors.fill: parent
        anchors.topMargin: Qt.platform.pluginName === "wayland" ? 0 : 26
        Component.onCompleted: push(Qt.resolvedUrl("Home.qml"), { backend: backend })
    }

    // Development: `--screenshots=<dir>` walks through the main pages.
    Timer {
        readonly property string dir: {
            const a = Qt.application.arguments.find(s => s.startsWith("--screenshots="))
            return a ? a.split("=")[1] : ""
        }
        property int step: 0
        interval: 1300
        repeat: true
        running: dir.length > 0
        onTriggered: {
            const save = n => win.contentItem.grabToImage(r => r.saveToFile(dir + "/" + n + ".png"))
            const open = f => stack.push(Qt.resolvedUrl(f), { backend: backend })
            const steps = [
                () => save("home"),
                () => open("CategoryPage.qml"),
                () => save("system"),
                () => { stack.pop(); open("WifiPage.qml") },
                () => save("wifi"),
                () => { stack.pop(); open("ColorsPage.qml") },
                () => save("colors"),
                () => { stack.pop(); open("BatteryPage.qml") },
                () => save("battery"),
                () => { stack.pop(); open("AboutPage.qml") },
                () => save("about"),
                () => { stack.pop(); open("BluetoothPage.qml") },
                () => save("bluetooth"),
            ]
            if (step < steps.length) steps[step]()
            else Qt.quit()
            step++
        }
    }
}
