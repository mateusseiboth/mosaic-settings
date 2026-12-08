import QtQuick
import Mosaic.Controls

// Tema (escuro ou claro, em theme.ini `background`) e cor de destaque: as
// 20 cores clássicas. A escolha vale para todos os apps e o shell, na hora.
SettingsPage {
    id: page
    title: "Personalização"
    header: "cores"

    readonly property var themes: [{ id: "dark", text: "Escuro" }, { id: "light", text: "Claro" }]

    ConfigValue { id: themeMode; backend: page.backend; file: "theme"; key: "background"; fallback: "dark" }

    ListPicker {
        width: parent.width
        header: "Escolha seu tema"
        model: page.themes
        autoSelect: false
        currentIndex: Math.max(0, page.themes.findIndex(t => t.id === themeMode.value))
        // Relê o arquivo na hora: o app troca de tema sem esperar a leitura periódica.
        onActivated: (i) => { themeMode.set(page.themes[i].id); Theme.reload() }
    }

    Label { text: "Escolha sua cor de destaque"; textStyle: "subtle" }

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
                    color: "#ffffff"
                    font.family: Theme.fontFamily
                    font.pixelSize: 12
                }
            }
        }
    }
}
