import QtQuick
import Mosaic.Controls

// Mais opções de facilidade de acesso: tamanho do texto, em porcentagem
// (shell.ini text_scale, de 100 a 200).
SettingsPage {
    id: page
    title: "Facilidade de acesso"
    header: "mais opções"

    ConfigValue { id: textScale; backend: page.backend; key: "text_scale"; fallback: "100" }

    readonly property int textPercent: parseInt(textScale.value) || 100

    Slider {
        width: parent.width
        header: "Tamanho do texto"
        from: 100; to: 200; stepSize: 10
        value: page.textPercent
        onMoved: textScale.set(Math.round(value))
    }
    Label {
        width: parent.width
        text: "Exemplo de texto"
        font.pixelSize: Theme.fontNormal * page.textPercent / 100
    }
    Label { text: page.textPercent + "%"; textStyle: "subtle" }
}
