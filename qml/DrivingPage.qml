import QtQuick
import Mosaic.Controls

// Modo de condução: liga sozinho quando o telefone conecta ao Bluetooth do
// carro; silencia notificações e, se quiser, chamadas e mensagens, responde
// automaticamente e lê as mensagens em voz alta (voz de Fala). O shell faz
// tudo isso; aqui ficam as escolhas, em shell.ini (driving_*).
SettingsPage {
    id: page
    title: "Sistema"
    header: "modo de condução"

    ConfigValue { id: on; backend: page.backend; key: "driving_mode"; fallback: "false" }
    ConfigValue { id: device; backend: page.backend; key: "driving_device"; fallback: "" }
    ConfigValue { id: ignoreTexts; backend: page.backend; key: "driving_ignore_texts"; fallback: "true" }
    ConfigValue { id: ignoreCalls; backend: page.backend; key: "driving_ignore_calls"; fallback: "false" }
    ConfigValue { id: reply; backend: page.backend; key: "driving_reply"; fallback: "texts" }
    ConfigValue { id: replyText; backend: page.backend; key: "driving_reply_text"; fallback: page.defaultReply }
    ConfigValue { id: readAloud; backend: page.backend; key: "driving_read_aloud"; fallback: "false" }

    readonly property string defaultReply: "Estou dirigindo. Respondo assim que puder."
    readonly property var paired: (backend ? JSON.parse(backend.btDevicesJson) : []).filter(d => d.paired)
    readonly property var replyChoices: [
        { key: "none", text: "ninguém" },
        { key: "texts", text: "mensagens" },
        { key: "calls", text: "chamadas" },
        { key: "both", text: "chamadas e mensagens" },
    ]

    ToggleSwitch {
        width: parent.width
        header: "Modo de condução"
        autoToggle: false
        checked: on.isOn
        onToggled: on.set(!checked)
    }

    Label {
        width: parent.width
        visible: page.paired.length === 0
        text: "Emparelhe o Bluetooth do carro em Bluetooth para usar o modo de condução."
        textStyle: "subtle"
    }
    ListPicker {
        width: parent.width
        visible: page.paired.length > 0
        enabled: on.isOn
        header: "Ligar quando conectar a"
        model: page.paired.map(d => ({ text: d.name }))
        currentIndex: page.paired.findIndex(d => d.path === device.value)
        placeholder: "escolha o carro"
        autoSelect: false

        onActivated: (i) => { if (page.paired[i]) device.set(page.paired[i].path) }
    }

    ToggleSwitch {
        width: parent.width
        enabled: on.isOn
        header: "Ignorar mensagens"
        autoToggle: false
        checked: ignoreTexts.isOn
        onToggled: ignoreTexts.set(!checked)
    }
    ToggleSwitch {
        width: parent.width
        enabled: on.isOn
        header: "Ignorar chamadas"
        autoToggle: false
        checked: ignoreCalls.isOn
        onToggled: ignoreCalls.set(!checked)
    }
    ToggleSwitch {
        width: parent.width
        enabled: on.isOn
        header: "Ler mensagens em voz alta"
        autoToggle: false
        checked: readAloud.isOn
        onToggled: readAloud.set(!checked)
    }

    ListPicker {
        width: parent.width
        enabled: on.isOn
        header: "Enviar resposta automática para"
        model: page.replyChoices
        currentIndex: Math.max(0, page.replyChoices.findIndex(c => c.key === reply.value))
        autoSelect: false

        onActivated: (i) => { if (page.replyChoices[i]) reply.set(page.replyChoices[i].key) }
    }
    Column {
        width: parent.width
        visible: reply.value !== "none"
        Label { text: "Resposta"; textStyle: "subtle" }
        Label { width: parent.width; text: replyText.value; wrapMode: Text.Wrap }
    }
    Button {
        visible: reply.value !== "none"
        enabled: on.isOn
        text: "editar resposta"
        onClicked: editReply.show(replyText.value)
    }

    InputDialog {
        id: editReply
        parent: page
        title: "Resposta automática"
        label: "Mensagem"
        onAccepted: (text) => {
            replyText.set(text.trim().length > 0 ? text.trim() : page.defaultReply)
            editReply.close()
        }
    }
}
