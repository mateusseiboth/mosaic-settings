import QtQuick
import Mosaic.Controls

// Uma página de privacidade (localização, câmera, microfone, contatos,
// calendário): a permissão geral e a lista de apps, em privacy.ini, seção
// `kind` (chave `enabled` e uma chave por app).
SettingsPage {
    id: page
    title: "Privacidade"
    header: texts.header

    property string kind: "camera"

    readonly property var textsByKind: ({
        location: { header: "localização", toggle: "Localização",
                    apps: "Escolha os aplicativos que podem usar sua localização" },
        camera: { header: "câmera", toggle: "Permitir que aplicativos usem minha câmera",
                  apps: "Escolha os aplicativos que podem usar sua câmera" },
        microphone: { header: "microfone", toggle: "Permitir que aplicativos usem meu microfone",
                      apps: "Escolha os aplicativos que podem usar seu microfone" },
        contacts: { header: "contatos", toggle: "Permitir que aplicativos acessem meus contatos",
                    apps: "Escolha os aplicativos que podem acessar seus contatos" },
        calendar: { header: "calendário", toggle: "Permitir que aplicativos acessem meu calendário",
                    apps: "Escolha os aplicativos que podem acessar seu calendário" },
    })
    readonly property var texts: textsByKind[kind] || textsByKind.camera

    ConfigValue { id: allowed; backend: page.backend; file: "privacy"; section: page.kind; key: "enabled"; fallback: "true" }

    ToggleSwitch {
        width: parent.width
        header: page.texts.toggle
        autoToggle: false
        checked: allowed.isOn
        onToggled: allowed.set(!checked)
    }

    Label { width: parent.width; text: page.texts.apps; textStyle: "mediumLarge" }
    AppSwitchList {
        width: parent.width
        enabled: allowed.isOn
        backend: page.backend
        file: "privacy"
        section: page.kind
    }
}
