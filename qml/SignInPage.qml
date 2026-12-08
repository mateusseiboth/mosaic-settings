import QtQuick
import Mosaic.Controls

// Opções de entrada: trocar o PIN da tela de bloqueio, que é a senha do
// usuário (o backend conversa com o passwd).
SettingsPage {
    id: page
    title: "Contas"
    header: "opções de entrada"

    property string currentPin
    property string newPin
    property bool busy: false
    property string result

    Label { text: "PIN"; textStyle: "mediumLarge" }
    Label {
        width: parent.width
        text: "Use o PIN para desbloquear o telefone."
        textStyle: "subtle"
    }
    Button {
        text: "alterar"
        enabled: !page.busy
        onClicked: {
            page.result = ""
            askCurrent.show("")
        }
    }
    ProgressBar {
        width: parent.width
        visible: page.busy
        indeterminate: true
    }
    Label {
        width: parent.width
        visible: page.result.length > 0
        text: page.result
    }

    Connections {
        target: page.backend ? page.backend : null
        ignoreUnknownSignals: true
        function onPinChanged(message) {
            page.busy = false
            page.result = message.length > 0 ? message : "Seu PIN foi alterado."
        }
    }

    InputDialog {
        id: askCurrent
        parent: page
        title: "PIN atual"
        label: "PIN atual"
        acceptText: "avançar"
        echoMode: TextInput.Password
        inputMethodHints: Qt.ImhDigitsOnly
        onAccepted: (text) => {
            if (text.length === 0) return
            page.currentPin = text
            askCurrent.close()
            askNew.show("")
        }
    }
    InputDialog {
        id: askNew
        parent: page
        title: "Novo PIN"
        label: "Novo PIN (4 dígitos ou mais)"
        acceptText: "avançar"
        echoMode: TextInput.Password
        inputMethodHints: Qt.ImhDigitsOnly
        onAccepted: (text) => {
            if (!/^\d{4,}$/.test(text)) {
                askNew.hint = "Use 4 dígitos ou mais."
                return
            }
            page.newPin = text
            askNew.close()
            confirm.show("")
        }
    }
    InputDialog {
        id: confirm
        parent: page
        title: "Confirmar PIN"
        label: "Digite o novo PIN de novo"
        echoMode: TextInput.Password
        inputMethodHints: Qt.ImhDigitsOnly
        onAccepted: (text) => {
            if (text !== page.newPin) {
                confirm.hint = "Os PINs não são iguais."
                return
            }
            confirm.close()
            page.busy = true
            page.backend.changePin(page.currentPin, page.newPin)
            page.currentPin = ""
            page.newPin = ""
        }
    }
}
