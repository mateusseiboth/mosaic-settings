import QtQuick

// Um valor de ~/.config/mosaic/<file>.ini. É lido quando a página abre e
// gravado na hora em que muda; o shell relê esses arquivos a cada poucos
// segundos, então a mudança chega a ele sozinha.
QtObject {
    id: cfg

    property var backend
    property string file: "shell"
    property string section: file
    property string key
    // Usado quando o arquivo ainda não tem a chave.
    property string fallback
    property string value: fallback

    readonly property bool isOn: value === "true"
    // Valor de lista ("a,b,c").
    readonly property var list: value.split(",").map(s => s.trim()).filter(s => s.length > 0)

    function reload() {
        if (!backend || key.length === 0) return
        const saved = backend.setting(file, section, key)
        value = saved.length > 0 ? saved : fallback
    }

    function set(v) {
        const text = String(v)
        if (text === value) return
        value = text
        if (backend) backend.setSetting(file, section, key, text)
    }

    onBackendChanged: reload()
    Component.onCompleted: reload()
}
