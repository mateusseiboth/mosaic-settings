import QtQuick
import Mosaic.Controls

// As configurações de mensagens ficam no próprio app Mensagens.
SettingsPage {
    id: page
    title: "Sistema"
    header: "mensagens"

    Link {
        width: parent.width
        text: "Abrir as configurações do Mensagens"
        onClicked: page.backend.launchApp("org.mosaic.Messaging")
    }
}
