import QtQuick
import Mosaic.Controls

// Settings home (10 Mobile layout): search box, then the categories with an
// accent glyph and a line of what's inside.
SettingsPage {
    id: home
    title: "Configurações"

    // Every page, for the search box.
    readonly property var index: [
        { name: "Wi-Fi", page: "WifiPage.qml", words: "rede internet wireless sem fio" },
        { name: "Modo avião", page: "AirplanePage.qml", words: "avião rádio" },
        { name: "Bluetooth", page: "BluetoothPage.qml", words: "dispositivos fone" },
        { name: "Tela", page: "DisplayPage.qml", words: "brilho" },
        { name: "Bateria", page: "BatteryPage.qml", words: "energia carga" },
        { name: "Armazenamento", page: "StoragePage.qml", words: "espaço disco memória" },
        { name: "Sons", page: "SoundPage.qml", words: "volume silencioso toque" },
        { name: "Cores", page: "ColorsPage.qml", words: "destaque tema cor personalização" },
        { name: "Data e hora", page: "DateTimePage.qml", words: "relógio fuso horário" },
        { name: "Sobre", page: "AboutPage.qml", words: "informações versão kernel modelo" },
    ]

    function open(page, extra) {
        home.stack.push(Qt.resolvedUrl(page), Object.assign({ backend: home.backend }, extra || {}))
    }

    TextBox {
        id: search
        width: parent.width
        placeholder: "Localizar uma configuração"
    }

    // Search results replace the categories while typing.
    Column {
        width: parent.width
        visible: search.text.length > 0
        Repeater {
            model: {
                const q = search.text.toLowerCase()
                return home.index.filter(e => (e.name + " " + e.words).toLowerCase().includes(q))
            }
            delegate: ListItem {
                required property var modelData
                width: parent.width
                title: modelData.name
                onClicked: home.open(modelData.page)
            }
        }
    }

    Repeater {
        model: search.text.length > 0 ? [] : [
            { name: "Sistema", desc: "Tela, bateria, armazenamento, sobre", icon: "phone",
              items: [["Tela", "DisplayPage.qml"], ["Bateria", "BatteryPage.qml"],
                      ["Armazenamento", "StoragePage.qml"], ["Sobre", "AboutPage.qml"]] },
            { name: "Dispositivos", desc: "Bluetooth", icon: "bluetooth",
              items: [["Bluetooth", "BluetoothPage.qml"]] },
            { name: "Rede e sem fio", desc: "Wi-Fi, modo avião", icon: "wifi",
              items: [["Wi-Fi", "WifiPage.qml"], ["Modo avião", "AirplanePage.qml"]] },
            { name: "Personalização", desc: "Cores, sons", icon: "paint_brush",
              items: [["Cores", "ColorsPage.qml"], ["Sons", "SoundPage.qml"]] },
            { name: "Hora e idioma", desc: "Data e hora", icon: "clock",
              items: [["Data e hora", "DateTimePage.qml"]] },
        ]
        delegate: Tilt {
            id: cat
            required property var modelData
            width: parent.width
            height: 66
            onClicked: home.open("CategoryPage.qml", { items: modelData.items, category: modelData.name })

            Icon {
                anchors.verticalCenter: parent.verticalCenter
                name: cat.modelData.icon
                size: 34
                color: Theme.accent
            }
            Column {
                x: 58
                anchors.verticalCenter: parent.verticalCenter
                width: parent.width - x
                Text {
                    text: cat.modelData.name
                    color: Theme.foreground
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontMediumLarge
                }
                Text {
                    width: parent.width
                    text: cat.modelData.desc
                    elide: Text.ElideRight
                    color: Theme.subtle
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontSmall
                }
            }
        }
    }
}
