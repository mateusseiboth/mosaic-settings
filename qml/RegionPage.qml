import QtQuick
import Mosaic.Controls

// Região: país (shell.ini country, código ISO) e formato regional (datas,
// horas e números, pelo localed).
SettingsPage {
    id: page
    title: "Hora e idioma"
    header: "região"

    readonly property var localeInfo: backend ? JSON.parse(backend.localeJson) : ({})
    readonly property var formats: backend ? JSON.parse(backend.locales()) : []
    readonly property var sample: Qt.locale((localeInfo.formats || "pt_BR").split(".")[0])
    property bool changed: false

    readonly property var countries: [
        { code: "DE", name: "Alemanha" },
        { code: "AR", name: "Argentina" },
        { code: "BO", name: "Bolívia" },
        { code: "BR", name: "Brasil" },
        { code: "CA", name: "Canadá" },
        { code: "CL", name: "Chile" },
        { code: "CO", name: "Colômbia" },
        { code: "ES", name: "Espanha" },
        { code: "US", name: "Estados Unidos" },
        { code: "FR", name: "França" },
        { code: "IT", name: "Itália" },
        { code: "JP", name: "Japão" },
        { code: "MX", name: "México" },
        { code: "PY", name: "Paraguai" },
        { code: "PE", name: "Peru" },
        { code: "PT", name: "Portugal" },
        { code: "GB", name: "Reino Unido" },
        { code: "UY", name: "Uruguai" },
        { code: "VE", name: "Venezuela" },
    ]

    ConfigValue { id: country; backend: page.backend; key: "country"; fallback: "BR" }

    ListPicker {
        width: parent.width
        header: "País ou região"
        model: page.countries
        textRole: "name"
        autoSelect: false
        currentIndex: page.countries.findIndex(c => c.code === country.value)
        onActivated: (i) => country.set(page.countries[i].code)
    }

    ListPicker {
        width: parent.width
        header: "Formato regional"
        model: page.formats
        textRole: "name"
        autoSelect: false
        placeholder: page.localeInfo.formats_name || ""
        currentIndex: page.formats.findIndex(f => f.code === page.localeInfo.formats)
        onActivated: (i) => {
            page.backend.setFormats(page.formats[i].code)
            page.changed = true
        }
    }

    Column {
        width: parent.width
        Label { text: "Data abreviada"; textStyle: "subtle" }
        Label { text: new Date().toLocaleDateString(page.sample, Locale.ShortFormat) }
        Label { text: "Hora"; textStyle: "subtle" }
        Label { text: new Date().toLocaleTimeString(page.sample, Locale.ShortFormat) }
        Label { text: "Número"; textStyle: "subtle" }
        Label { text: Number(1234567.89).toLocaleString(page.sample, "f", 2) }
    }

    Label {
        visible: page.changed
        width: parent.width
        text: "Reinicie o telefone para usar o novo formato."
        textStyle: "accent"
    }
}
