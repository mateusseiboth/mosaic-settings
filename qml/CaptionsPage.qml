import QtQuick
import Mosaic.Controls

// Legendas ocultas: como o app Vídeos mostra as legendas (shell.ini
// captions, captions_size em %, captions_background).
SettingsPage {
    id: page
    title: "Facilidade de acesso"
    header: "legendas ocultas"

    ConfigValue { id: captions; backend: page.backend; key: "captions"; fallback: "true" }
    ConfigValue { id: size; backend: page.backend; key: "captions_size"; fallback: "100" }
    ConfigValue { id: background; backend: page.backend; key: "captions_background"; fallback: "true" }

    readonly property var sizes: [
        { value: "100", text: "pequeno" },
        { value: "150", text: "médio" },
        { value: "200", text: "grande" },
    ]

    ToggleSwitch {
        width: parent.width
        header: "Mostrar legendas"
        autoToggle: false
        checked: captions.isOn
        onToggled: captions.set(!checked)
    }
    ListPicker {
        width: parent.width
        enabled: captions.isOn
        header: "Tamanho do texto"
        model: page.sizes
        currentIndex: Math.max(0, page.sizes.findIndex(s => s.value === size.value))
        autoSelect: false

        onActivated: (i) => { if (page.sizes[i]) size.set(page.sizes[i].value) }
    }
    ToggleSwitch {
        width: parent.width
        enabled: captions.isOn
        header: "Fundo escuro atrás do texto"
        autoToggle: false
        checked: background.isOn
        onToggled: background.set(!checked)
    }

    // Prévia com as escolhas.
    Rectangle {
        width: parent.width
        height: 120
        color: "#3a3a3a"
        Rectangle {
            anchors.centerIn: sample
            width: sample.implicitWidth + 16
            height: sample.implicitHeight + 6
            color: "#bf000000"
            visible: background.isOn
        }
        Text {
            id: sample
            anchors.centerIn: parent
            text: "Exemplo de legenda"
            color: "#ffffff"
            font.family: Theme.fontFamily
            font.pixelSize: Theme.fontNormal * (parseInt(size.value) || 100) / 100
            style: background.isOn ? Text.Normal : Text.Outline
            styleColor: "#000000"
        }
    }
    Label {
        width: parent.width
        text: "O app Vídeos usa as legendas do vídeo ou um arquivo .srt com o mesmo nome."
        textStyle: "subtle"
    }
}
