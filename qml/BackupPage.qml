import QtQuick
import Mosaic.Controls

// Backup: configurações, contatos, chamadas, notas, alarmes e agenda (e as
// fotos, se quiser) num arquivo no telefone, num cartão ou num pendrive.
// O automático roda toda noite pelo shell (shell.ini backup_auto).
SettingsPage {
    id: page
    title: "Atualização e segurança"
    header: "backup"

    ConfigValue { id: auto; backend: page.backend; key: "backup_auto"; fallback: "false" }
    ConfigValue { id: photos; backend: page.backend; key: "backup_photos"; fallback: "false" }
    ConfigValue { id: destination; backend: page.backend; key: "backup_destination"; fallback: "" }

    readonly property var destinations: backend ? JSON.parse(backend.backupDestinations()) : []
    // A pasta escolhida, ou a do telefone se ela sumiu (pendrive removido).
    readonly property string destPath: {
        const chosen = destinations.find(d => d.path === destination.value)
        return chosen ? chosen.path : (destinations.length ? destinations[0].path : "")
    }
    property string lastBackup: ""
    property bool busy: false
    property string result

    function refresh() { if (backend) lastBackup = backend.latestBackup(destPath) }
    onDestPathChanged: refresh()

    Connections {
        target: page.backend ? page.backend : null
        ignoreUnknownSignals: true
        function onBackupFinished(message) {
            page.busy = false
            page.result = message.length > 0 ? message : page.doneText
            page.refresh()
        }
    }
    property string doneText

    ToggleSwitch {
        width: parent.width
        header: "Backup automático"
        autoToggle: false
        checked: auto.isOn
        onToggled: auto.set(!checked)
    }
    Label {
        width: parent.width
        text: "Faz um backup todo dia às 3h."
        textStyle: "subtle"
    }
    ToggleSwitch {
        width: parent.width
        header: "Incluir fotos"
        autoToggle: false
        checked: photos.isOn
        onToggled: photos.set(!checked)
    }
    ListPicker {
        width: parent.width
        header: "Salvar em"
        model: page.destinations.map(d => ({ text: d.name }))
        currentIndex: Math.max(0, page.destinations.findIndex(d => d.path === page.destPath))
        autoSelect: false

        onActivated: (i) => { if (page.destinations[i]) destination.set(page.destinations[i].path) }
    }
    Column {
        width: parent.width
        Label { text: "Último backup"; textStyle: "subtle" }
        Label { text: page.lastBackup || "Nenhum ainda" }
    }

    Row {
        spacing: Theme.margin
        Button {
            text: "fazer backup agora"
            enabled: !page.busy
            onClicked: {
                page.busy = true
                page.result = ""
                page.doneText = "Backup concluído."
                page.backend.startBackup(page.destPath, photos.isOn)
            }
        }
        Button {
            text: "restaurar"
            enabled: !page.busy && page.lastBackup.length > 0
            onClicked: confirmRestore.show()
        }
    }
    ProgressBar { width: parent.width; visible: page.busy; indeterminate: true }
    Label { width: parent.width; visible: page.result.length > 0; text: page.result }

    MessageBox {
        id: confirmRestore
        parent: page
        title: "Restaurar o backup?"
        message: "O backup de " + page.lastBackup + " vai substituir as configurações e os dados dos apps deste telefone."
        buttons: ["restaurar", "cancelar"]
        onClosed: (index) => {
            if (index !== 0) return
            page.busy = true
            page.result = ""
            page.doneText = "Backup restaurado. Reinicie o telefone para concluir."
            page.backend.startRestore(page.destPath)
        }
    }
}
