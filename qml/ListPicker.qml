import QtQuick
import QtQuick.Window
import Mosaic.Controls

// Escolha de um item numa lista, no estilo ListPicker do Windows Phone.
//
// Fechado, mostra o cabeçalho e uma caixa com o item atual. Com até
// `inlineLimit` itens, a caixa se desenrola ali mesmo mostrando todos (o
// atual na cor de destaque); com mais, a lista ocupa a tela inteira, com o
// cabeçalho em maiúsculas e os itens grandes em minúsculas entrando como
// uma catraca. Voltar fecha a lista sem escolher.
//
// `model` é uma lista de textos ou de objetos com o texto em `textRole`.
// Escrito para ir depois para o Mosaic.Controls: só depende do Theme.
Item {
    id: picker

    property string header
    // Título da lista em tela cheia (o cabeçalho, se vazio).
    property string fullModeHeader
    property var model: []
    property string textRole: "text"
    property int currentIndex: -1
    // Texto da caixa quando nada está escolhido.
    property string placeholder
    property int inlineLimit: 5
    // false: um toque só emite activated() e `currentIndex` segue o que
    // estiver ligado a ele (por exemplo, o valor real do sistema).
    property bool autoSelect: true

    readonly property int count: model ? model.length : 0
    readonly property bool isInline: count <= inlineLimit
    readonly property string currentText: textAt(currentIndex)
    property bool expanded: false

    signal activated(int index)

    function textAt(i) {
        if (i < 0 || i >= count) return ""
        const item = model[i]
        return typeof item === "object" && item !== null ? String(item[textRole]) : String(item)
    }

    function open() {
        if (!enabled || count === 0) return
        if (isInline) {
            expanded = true
            return
        }
        full.show()
    }

    function choose(i) {
        expanded = false
        full.hide()
        if (autoSelect) currentIndex = i
        activated(i)
    }

    readonly property real rowHeight: 44
    readonly property real closedHeight: 48

    implicitWidth: 300
    implicitHeight: box.y + box.height
    opacity: enabled ? 1 : 0.4

    Label {
        id: headerLabel
        width: parent.width
        text: picker.header
        textStyle: "subtle"
        visible: text.length > 0
    }

    Rectangle {
        id: box
        y: headerLabel.visible ? headerLabel.height + 4 : 0
        width: parent.width
        height: picker.expanded ? picker.count * picker.rowHeight + 8 : picker.closedHeight
        Behavior on height { NumberAnimation { duration: Theme.durationNormal; easing.type: Easing.OutCubic } }
        color: picker.expanded ? Theme.textBoxFocused : "transparent"
        border.color: picker.expanded ? Theme.accent : Theme.foreground
        border.width: 2.7
        clip: true

        // Fechado: só o item atual (lista grande, ou nada escolhido).
        Text {
            visible: !picker.isInline || (picker.currentIndex < 0 && !picker.expanded)
            anchors.fill: parent
            anchors.leftMargin: 12
            anchors.rightMargin: 12
            verticalAlignment: Text.AlignVCenter
            elide: Text.ElideRight
            text: picker.currentText.length > 0 ? picker.currentText : picker.placeholder
            color: picker.currentText.length > 0 ? Theme.foreground : Theme.subtle
            font.family: Theme.fontFamily
            font.pixelSize: Theme.fontMedium
        }

        // Lista curta: todos os itens numa coluna que desliza até o atual
        // quando fechada e se desenrola quando aberta.
        Column {
            visible: picker.isInline && (picker.currentIndex >= 0 || picker.expanded)
            x: 12
            width: parent.width - 24
            y: picker.expanded ? 4 : (picker.closedHeight - picker.rowHeight) / 2 - Math.max(0, picker.currentIndex) * picker.rowHeight
            Behavior on y { NumberAnimation { duration: Theme.durationNormal; easing.type: Easing.OutCubic } }

            Repeater {
                model: picker.isInline ? picker.count : 0
                delegate: Item {
                    id: row
                    required property int index
                    width: parent.width
                    height: picker.rowHeight
                    Text {
                        anchors.verticalCenter: parent.verticalCenter
                        width: parent.width
                        elide: Text.ElideRight
                        text: picker.textAt(row.index)
                        color: !picker.expanded ? Theme.foreground
                             : row.index === picker.currentIndex ? Theme.accent
                             : Theme.textBoxText
                        font.family: Theme.fontFamily
                        font.pixelSize: Theme.fontMedium
                    }
                    MouseArea {
                        anchors.fill: parent
                        enabled: picker.expanded
                        onClicked: picker.choose(row.index)
                    }
                }
            }
        }

        MouseArea {
            anchors.fill: parent
            enabled: !picker.expanded
            onClicked: picker.open()
        }
    }

    // Lista em tela cheia, por cima da janela inteira.
    Rectangle {
        id: full
        parent: picker.Window.window ? picker.Window.window.contentItem : picker
        anchors.fill: parent
        z: 1000
        color: Theme.background
        visible: opacity > 0
        opacity: isOpen ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: Theme.durationFast } }

        property bool isOpen: false
        property Item previousFocus: null

        function show() {
            previousFocus = picker.Window.activeFocusItem
            isOpen = true
            list.positionViewAtIndex(Math.max(0, picker.currentIndex), ListView.Contain)
            forceActiveFocus()
        }
        function hide() {
            if (!isOpen) return
            isOpen = false
            if (previousFocus) previousFocus.forceActiveFocus()
        }

        Keys.onBackPressed: (e) => { hide(); e.accepted = true }
        Keys.onEscapePressed: (e) => { hide(); e.accepted = true }

        // Toques no vazio não chegam à página de baixo.
        MouseArea { anchors.fill: parent }

        Text {
            id: fullHeader
            x: Theme.pageMargin
            y: Theme.pageMargin * 2
            width: parent.width - Theme.pageMargin * 2
            elide: Text.ElideRight
            text: (picker.fullModeHeader || picker.header).toUpperCase()
            color: Theme.subtle
            font.family: Theme.fontFamily
            font.pixelSize: Theme.fontSmall
            font.weight: Font.DemiBold
        }

        ListView {
            id: list
            anchors {
                top: fullHeader.bottom; topMargin: Theme.pageMargin
                left: parent.left; right: parent.right; bottom: parent.bottom
            }
            model: picker.isInline ? 0 : picker.count
            clip: true

            delegate: Item {
                id: fullRow
                required property int index
                width: ListView.view.width
                height: 64

                transform: Rotation {
                    origin.x: 0
                    origin.y: fullRow.height / 2
                    axis { x: 0; y: 1; z: 0 }
                    angle: full.isOpen ? 0 : -80
                    Behavior on angle {
                        SequentialAnimation {
                            PauseAnimation { duration: Math.min(fullRow.index, 10) * 35 }
                            NumberAnimation { duration: 260; easing.type: Easing.OutQuart }
                        }
                    }
                }

                Text {
                    x: Theme.pageMargin
                    width: parent.width - Theme.pageMargin * 2
                    anchors.verticalCenter: parent.verticalCenter
                    elide: Text.ElideRight
                    text: picker.textAt(fullRow.index).toLowerCase()
                    color: fullRow.index === picker.currentIndex ? Theme.accent : Theme.foreground
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontLarge
                    font.weight: Font.Light
                    scale: tap.pressed ? 0.96 : 1
                    transformOrigin: Item.Left
                }

                MouseArea {
                    id: tap
                    anchors.fill: parent
                    onClicked: picker.choose(fullRow.index)
                }
            }
        }
    }
}
