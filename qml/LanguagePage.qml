import QtQuick
import Mosaic.Controls

// Idioma do telefone (LANG, pelo localed).
SettingsPage {
    id: page
    title: "Hora e idioma"
    header: "idioma"

    readonly property var localeInfo: backend ? JSON.parse(backend.localeJson) : ({})
    readonly property var languages: backend ? JSON.parse(backend.locales()) : []
    property bool changed: false

    ListPicker {
        width: parent.width
        header: "Idioma do telefone"
        model: page.languages
        textRole: "name"
        autoSelect: false
        placeholder: page.localeInfo.language_name || ""
        currentIndex: page.languages.findIndex(l => l.code === page.localeInfo.language)
        onActivated: (i) => {
            page.backend.setLanguage(page.languages[i].code)
            page.changed = true
        }
    }

    Label {
        visible: page.changed
        width: parent.width
        text: "Reinicie o telefone para usar o novo idioma."
        textStyle: "accent"
    }
}
