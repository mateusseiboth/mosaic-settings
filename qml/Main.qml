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
            // [arquivo da página, nome da captura]
            const pages = [
                ["WifiPage.qml", "wifi"],
                ["ColorsPage.qml", "colors"],
                ["BatteryPage.qml", "battery"],
                ["AboutPage.qml", "about"],
                ["BluetoothPage.qml", "bluetooth"],
                ["DisplayPage.qml", "display"],
                ["NotificationsPage.qml", "notifications"],
                ["StoragePage.qml", "storage"],
                ["CellularPage.qml", "cellular"],
                ["DataUsagePage.qml", "datausage"],
                ["HotspotPage.qml", "hotspot"],
                ["KeyboardPage.qml", "keyboard"],
                ["StartPage.qml", "start"],
                ["SoundPage.qml", "sounds"],
                ["AccountPage.qml", "account"],
                ["RegionPage.qml", "region"],
                ["PrivacyPage.qml", "privacy"],
                ["UpdatePage.qml", "update"],
                ["ProxyPage.qml", "proxy"],
                ["HighContrastPage.qml", "highcontrast"],
                ["NarratorPage.qml", "narrator"],
                ["MagnifierPage.qml", "magnifier"],
                ["CaptionsPage.qml", "captions"],
                ["SpeechPage.qml", "speech"],
                ["SignInPage.qml", "signin"],
                ["BackupPage.qml", "backup"],
                ["DrivingPage.qml", "driving"],
            ]
            const steps = [
                () => save("home"),
                () => stack.get(0).openCategory(0),
                () => save("system"),
                // No Array.flatMap in Qt's JavaScript engine: reduce + concat.
                ...pages.reduce((all, [file, name]) => all.concat([
                    () => { stack.pop(); open(file) },
                    () => save(name),
                ]), []),
            ]
            if (step < steps.length) steps[step]()
            else Qt.quit()
            step++
        }
    }
}
