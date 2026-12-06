import QtQuick
import Mosaic.Controls

SettingsPage {
    id: page
    title: "Rede e sem fio"
    header: "modo avião"
    readonly property bool on: backend && !backend.wifiEnabled && !backend.wwanEnabled && !backend.btEnabled

    Label { width: parent.width; text: "Desliga todas as conexões sem fio: celular, Wi-Fi e Bluetooth."; textStyle: "subtle" }
    ToggleSwitch {
        width: parent.width
        header: "Status"
        autoToggle: false
        checked: page.on
        onToggled: page.backend.setAirplane(!page.on)
    }
}
