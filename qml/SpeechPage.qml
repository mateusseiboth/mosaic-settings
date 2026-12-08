import QtQuick
import QtTextToSpeech
import Mosaic.Controls

// Fala: a voz que lê em voz alta (Narrador à parte, que usa a do Orca),
// por exemplo as mensagens no modo de condução. shell.ini speech_voice e
// speech_rate (-5 a 5).
SettingsPage {
    id: page
    title: "Hora e idioma"
    header: "fala"

    TextToSpeech { id: tts }

    ConfigValue { id: voiceName; backend: page.backend; key: "speech_voice"; fallback: "" }
    ConfigValue { id: rate; backend: page.backend; key: "speech_rate"; fallback: "0" }

    readonly property var voices: tts.availableVoices()
    readonly property int rateValue: parseInt(rate.value) || 0

    function applyVoice() {
        const match = voices.find(v => v.name === voiceName.value)
        if (match) tts.voice = match
        tts.rate = rateValue / 5
    }
    onVoicesChanged: applyVoice()

    Label {
        width: parent.width
        visible: page.voices.length === 0
        text: "Nenhuma voz instalada. Instale o speech-dispatcher ou o flite para ouvir a fala."
        textStyle: "subtle"
    }

    ListPicker {
        width: parent.width
        visible: page.voices.length > 0
        header: "Voz"
        model: page.voices.map(v => ({ text: v.name + (v.locale ? " (" + v.locale.nativeLanguageName + ")" : "") }))
        currentIndex: Math.max(0, page.voices.findIndex(v => v.name === voiceName.value))
        autoSelect: false
        onActivated: (i) => {
            if (!page.voices[i]) return
            voiceName.set(page.voices[i].name)
            page.applyVoice()
        }
    }

    Slider {
        width: parent.width
        visible: page.voices.length > 0
        header: "Velocidade"
        from: -5; to: 5; stepSize: 1
        value: page.rateValue
        onMoved: {
            rate.set(Math.round(value))
            page.applyVoice()
        }
    }

    Button {
        visible: page.voices.length > 0
        text: "ouvir exemplo"
        onClicked: {
            page.applyVoice()
            tts.say("Olá. Esta é a voz do seu telefone.")
        }
    }
}
