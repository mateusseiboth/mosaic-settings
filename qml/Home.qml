import QtQuick
import Mosaic.Controls

// Settings home (10 Mobile layout): search box, then the categories with an
// accent glyph and a line of what's inside.
SettingsPage {
    id: home
    title: "Configurações"

    // Every category and its pages, in the 10 Mobile order. `words` feed
    // the search box; `props` go to the page when it opens.
    readonly property var categories: [
        { name: "Sistema", desc: "Tela, notificações, energia", icon: "phone", items: [
            { name: "Tela", page: "DisplayPage.qml", words: "brilho automático tempo limite apagar luz noturna" },
            { name: "Luz noturna", page: "NightLightPage.qml", words: "cores quentes noite azul agendar", hidden: true },
            { name: "Notificações e ações", page: "NotificationsPage.qml", words: "ações rápidas central de ações tela de bloqueio aplicativos" },
            { name: "Mensagens", page: "MessagingPage.qml", words: "sms texto" },
            { name: "Economia de bateria", page: "BatteryPage.qml", words: "bateria energia carga economia" },
            { name: "Armazenamento", page: "StoragePage.qml", words: "espaço disco memória pastas" },
            { name: "Modo de condução", page: "UnavailablePage.qml", words: "carro dirigir",
              props: { title: "Sistema", header: "modo de condução", toggles: ["Modo de condução", "Ignorar chamadas", "Ignorar mensagens"] } },
            { name: "Sobre", page: "AboutPage.qml", words: "informações versão kernel modelo nome do telefone processador memória" },
        ] },
        { name: "Dispositivos", desc: "Bluetooth, teclado, USB", icon: "phone_laptop", items: [
            { name: "Bluetooth", page: "BluetoothPage.qml", words: "dispositivos fone emparelhar" },
            { name: "Teclado", page: "KeyboardPage.qml", words: "idioma layout sugestão previsão digitação maiúscula ponto" },
            { name: "Rotação de tela", page: "RotationPage.qml", words: "girar bloqueio orientação" },
            { name: "Conexão USB", page: "UnavailablePage.qml", words: "cabo computador",
              props: { title: "Dispositivos", header: "conexão USB", toggles: ["Avisar sobre problemas de USB"] } },
        ] },
        { name: "Rede e sem fio", desc: "Wi-Fi, modo avião, VPN", icon: "globe", items: [
            { name: "Celular e SIM", page: "CellularPage.qml", words: "dados móveis roaming 4g 5g operadora chip" },
            { name: "Wi-Fi", page: "WifiPage.qml", words: "rede internet wireless sem fio" },
            { name: "Modo avião", page: "AirplanePage.qml", words: "avião rádio" },
            { name: "Uso de dados", page: "DataUsagePage.qml", words: "consumo tráfego internet" },
            { name: "Hotspot móvel", page: "HotspotPage.qml", words: "compartilhamento de internet roteador ancoragem" },
            { name: "VPN", page: "VpnPage.qml", words: "rede privada túnel" },
            { name: "Proxy", page: "UnavailablePage.qml", words: "servidor",
              props: { title: "Rede e sem fio", header: "proxy", toggles: ["Usar um servidor proxy"] } },
        ] },
        { name: "Personalização", desc: "Início, cores, sons, tela de bloqueio", icon: "paint_brush", items: [
            { name: "Início", page: "StartPage.qml", words: "tela inicial blocos plano de fundo foto colunas" },
            { name: "Cores", page: "ColorsPage.qml", words: "destaque tema escuro claro cor" },
            { name: "Sons", page: "SoundPage.qml", words: "volume silencioso toque notificação campainha" },
            { name: "Tela de bloqueio", page: "LockScreenPage.qml", words: "plano de fundo status detalhado" },
        ] },
        { name: "Contas", desc: "Sua conta, opções de entrada", icon: "person", items: [
            { name: "Sua conta", page: "AccountPage.qml", words: "nome foto usuário" },
            { name: "Opções de entrada", page: "SignInPage.qml", words: "pin senha" },
        ] },
        { name: "Hora e idioma", desc: "Fala, região, data", icon: "local_language", items: [
            { name: "Data e hora", page: "DateTimePage.qml", words: "relógio fuso horário 24 horas" },
            { name: "Região", page: "RegionPage.qml", words: "país formato regional" },
            { name: "Idioma", page: "LanguagePage.qml", words: "língua" },
            { name: "Teclado", page: "KeyboardPage.qml", words: "" },
            { name: "Fala", page: "UnavailablePage.qml", words: "voz",
              props: { title: "Hora e idioma", header: "fala", toggles: ["Reconhecimento de fala"] } },
        ] },
        { name: "Facilidade de acesso", desc: "Narrador, lupa, alto contraste", icon: "accessibility", items: [
            { name: "Narrador", page: "UnavailablePage.qml", words: "leitor de tela voz",
              props: { title: "Facilidade de acesso", header: "narrador", toggles: ["Narrador"] } },
            { name: "Lupa", page: "UnavailablePage.qml", words: "zoom ampliar",
              props: { title: "Facilidade de acesso", header: "lupa", toggles: ["Lupa"] } },
            { name: "Alto contraste", page: "UnavailablePage.qml", words: "cores",
              props: { title: "Facilidade de acesso", header: "alto contraste", toggles: ["Alto contraste"] } },
            { name: "Legendas ocultas", page: "UnavailablePage.qml", words: "legendas vídeo",
              props: { title: "Facilidade de acesso", header: "legendas ocultas", toggles: ["Legendas ocultas"] } },
            { name: "Mais opções", page: "MoreOptionsPage.qml", words: "tamanho do texto fonte letra" },
        ] },
        { name: "Privacidade", desc: "Localização, câmera", icon: "lock_closed", items: [
            { name: "Localização", page: "PrivacyPage.qml", words: "gps", props: { kind: "location" } },
            { name: "Câmera", page: "PrivacyPage.qml", words: "foto", props: { kind: "camera" } },
            { name: "Microfone", page: "PrivacyPage.qml", words: "áudio gravar", props: { kind: "microphone" } },
            { name: "Contatos", page: "PrivacyPage.qml", words: "pessoas", props: { kind: "contacts" } },
            { name: "Calendário", page: "PrivacyPage.qml", words: "agenda compromissos", props: { kind: "calendar" } },
        ] },
        { name: "Atualização e segurança", desc: "Atualização do telefone, backup", icon: "arrow_sync", items: [
            { name: "Atualização do telefone", page: "UpdatePage.qml", words: "atualizar pacotes versão" },
            { name: "Backup", page: "UnavailablePage.qml", words: "cópia de segurança restaurar",
              props: { title: "Atualização e segurança", header: "backup", toggles: ["Backup automático"] } },
            { name: "Para desenvolvedores", page: "DeveloperPage.qml", words: "ssh acesso remoto desenvolvedor" },
        ] },
    ]

    // Every page once, for the search box.
    readonly property var index: {
        const seen = {}
        const all = []
        for (const c of categories) {
            for (const item of c.items) {
                if (seen[item.name]) continue
                seen[item.name] = true
                all.push(item)
            }
        }
        return all
    }

    function open(page, props) {
        home.stack.push(Qt.resolvedUrl(page), Object.assign({ backend: home.backend }, props || {}))
    }

    function openCategory(i) {
        const c = categories[i]
        open("CategoryPage.qml", { category: c.name, items: c.items.filter(item => !item.hidden) })
    }

    TextBox {
        id: search
        width: parent.width
        placeholder: "Localizar uma configuração"
    }

    // Search results replace the categories while typing.
    Column {
        width: parent.width
        visible: search.text.length > 0
        Repeater {
            model: {
                const q = search.text.toLowerCase()
                return home.index.filter(e => (e.name + " " + e.words).toLowerCase().includes(q))
            }
            delegate: ListItem {
                required property var modelData
                width: parent.width
                title: modelData.name
                onClicked: home.open(modelData.page, modelData.props)
            }
        }
    }

    Repeater {
        model: search.text.length > 0 ? [] : home.categories
        delegate: Tilt {
            id: cat
            required property var modelData
            required property int index
            width: parent.width
            height: 66
            onClicked: home.openCategory(cat.index)

            Icon {
                anchors.verticalCenter: parent.verticalCenter
                name: cat.modelData.icon
                size: 34
                color: Theme.accent
            }
            Column {
                x: 58
                anchors.verticalCenter: parent.verticalCenter
                width: parent.width - x
                Text {
                    text: cat.modelData.name
                    color: Theme.foreground
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontMediumLarge
                }
                Text {
                    width: parent.width
                    text: cat.modelData.desc
                    elide: Text.ElideRight
                    color: Theme.subtle
                    font.family: Theme.fontFamily
                    font.pixelSize: Theme.fontSmall
                }
            }
        }
    }
}
