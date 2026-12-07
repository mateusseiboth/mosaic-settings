import QtQuick
import Mosaic.Controls

// "Plano de fundo": nenhum ou uma foto, com a prévia da foto escolhida.
// O caminho da foto (ou "" para nenhum) fica no `config` recebido.
Column {
    id: chooser

    // A página que abre o seletor de fotos (tem `stack` e `backend`).
    property var host
    property var config

    readonly property bool hasPhoto: !!config && config.value.length > 0

    function choosePhoto() {
        chooser.host.stack.push(Qt.resolvedUrl("ImagePickerPage.qml"), {
            backend: chooser.host.backend,
            pick: path => chooser.config.set(path)
        })
    }

    spacing: Theme.margin

    ListPicker {
        width: parent.width
        header: "Plano de fundo"
        model: ["Nenhum", "Minha foto"]
        autoSelect: false
        currentIndex: chooser.hasPhoto ? 1 : 0
        onActivated: (i) => i === 0 ? chooser.config.set("") : chooser.choosePhoto()
    }

    Image {
        visible: chooser.hasPhoto
        width: Math.min(parent.width, 180)
        height: width * 16 / 9
        source: chooser.hasPhoto ? "file://" + chooser.config.value.split("/").map(encodeURIComponent).join("/") : ""
        sourceSize: Qt.size(width * 2, height * 2)
        fillMode: Image.PreserveAspectCrop
        asynchronous: true
        clip: true
    }

    Button {
        visible: chooser.hasPhoto
        text: "procurar"
        onClicked: chooser.choosePhoto()
    }
}
