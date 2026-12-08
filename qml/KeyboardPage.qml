import QtQuick
import Mosaic.Controls

// Teclado na tela: idiomas ativos e opções de digitação, em shell.ini
// (keyboard_*), que o teclado do shell lê.
SettingsPage {
    id: page
    title: "Dispositivos"
    header: "teclado"

    // Os layouts que o teclado do shell tem hoje.
    readonly property var layouts: [
        { id: "pt_BR", name: "Português (Brasil)" },
        { id: "en_US", name: "English (United States)" },
    ]
    readonly property var options: [
        { key: "keyboard_prediction", header: "Sugerir texto", fallback: "true" },
        { key: "keyboard_space_after_suggestion", header: "Inserir espaço após uma sugestão", fallback: "true" },
        { key: "keyboard_capitalize", header: "Primeira letra da frase em maiúscula", fallback: "true" },
        { key: "keyboard_double_space_period", header: "Dois espaços inserem um ponto final", fallback: "true" },
        { key: "keyboard_sound", header: "Sons das teclas", fallback: "true" },
        { key: "keyboard_vibrate", header: "Vibrar ao tocar nas teclas", fallback: "false" },
    ]

    function setLayout(id, on) {
        const rest = active.list.filter(l => l !== id)
        const next = on ? page.layouts.map(l => l.id).filter(l => rest.includes(l) || l === id) : rest
        active.set(next.join(","))
    }

    // Vazio: só o idioma do sistema.
    ConfigValue { id: active; backend: page.backend; key: "keyboard_layouts"; fallback: "" }

    Label { text: "Teclados"; textStyle: "mediumLarge" }
    Repeater {
        model: page.layouts
        delegate: CheckBox {
            required property var modelData
            width: parent.width
            text: modelData.name
            checked: active.list.includes(modelData.id)
            onCheckedChanged: page.setLayout(modelData.id, checked)
        }
    }

    Label { text: "Opções de digitação"; textStyle: "mediumLarge" }
    Repeater {
        model: page.options
        delegate: ToggleSwitch {
            id: option
            required property var modelData
            width: parent.width
            header: modelData.header
            autoToggle: false
            checked: optionValue.isOn
            onToggled: optionValue.set(!checked)

            ConfigValue {
                id: optionValue
                backend: page.backend
                key: option.modelData.key
                fallback: option.modelData.fallback
            }
        }
    }
}
