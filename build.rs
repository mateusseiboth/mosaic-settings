use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};

fn main() {
    let files = [
        "qml/Main.qml",
        "qml/SettingsPage.qml",
        "qml/Home.qml",
        "qml/CategoryPage.qml",
        "qml/WifiPage.qml",
        "qml/AirplanePage.qml",
        "qml/BluetoothPage.qml",
        "qml/DisplayPage.qml",
        "qml/BatteryPage.qml",
        "qml/StoragePage.qml",
        "qml/SoundPage.qml",
        "qml/ColorsPage.qml",
        "qml/DateTimePage.qml",
        "qml/AboutPage.qml",
    ]
    .map(QmlFile::from);
    CxxQtBuilder::new_qml_module(QmlModule::new("Mosaic.Settings").qml_files(files))
        .qt_module("Quick")
        .include_dir("include")
        .file("src/bridge.rs")
        .build();
}
