import QtQuick
import Mosaic.Controls

// Atualização do telefone: procura pacotes novos sem instalar nada.
SettingsPage {
    id: page
    title: "Atualização e segurança"
    header: "atualização do telefone"

    readonly property var updates: backend ? JSON.parse(backend.updatesJson) : ({})
    readonly property var packages: updates.packages || []

    function formatStatus() {
        if (page.updates.checking) return "Verificando atualizações…"
        if (!page.updates.checked) return ""
        if (page.updates.failed) return "Não foi possível verificar as atualizações. Verifique a conexão e tente novamente."
        if (page.packages.length === 0) return "Seu telefone está atualizado."
        if (page.packages.length === 1) return "Há 1 atualização disponível."
        return "Há " + page.packages.length + " atualizações disponíveis."
    }

    function formatCheckedAt() {
        const when = new Date((page.updates.checked_at || 0) * 1000)
        return "Última verificação: " + when.toLocaleDateString(Qt.locale(), Locale.ShortFormat)
             + ", " + Qt.formatTime(when, "HH:mm")
    }

    Label {
        width: parent.width
        visible: text.length > 0
        text: page.formatStatus()
        textStyle: "mediumLarge"
    }
    ProgressBar { width: parent.width; visible: !!page.updates.checking; indeterminate: true }
    Label {
        visible: !!page.updates.checked_at
        width: parent.width
        text: page.formatCheckedAt()
        textStyle: "subtle"
    }

    Button {
        enabled: !page.updates.checking
        text: "verificar atualizações"
        onClicked: page.backend.checkUpdates()
    }

    Label {
        visible: page.packages.length > 0
        width: parent.width
        text: "Para instalar, abra o Terminal."
        textStyle: "subtle"
    }
    Repeater {
        model: page.packages.slice(0, 100)
        delegate: Column {
            required property var modelData
            width: parent.width
            Label { width: parent.width; text: modelData.name }
            Label { width: parent.width; text: modelData.version; textStyle: "subtle" }
        }
    }
}
