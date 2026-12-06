//! `Backend` QML element: system state as properties (lists as JSON) and
//! the actions the pages call. D-Bus work runs on a worker thread.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("app_id.h");
        /// QGuiApplication::setDesktopFileName
        fn set_desktop_file_name(name: &QString);
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, wifi_enabled)]
        #[qproperty(bool, wwan_enabled)]
        #[qproperty(QString, networks_json)]
        #[qproperty(bool, bt_available)]
        #[qproperty(bool, bt_enabled)]
        #[qproperty(QString, bt_devices_json)]
        #[qproperty(f64, brightness)]
        #[qproperty(i32, battery)]
        #[qproperty(bool, charging)]
        #[qproperty(i32, battery_time)]
        #[qproperty(i32, volume)]
        #[qproperty(bool, muted)]
        #[qproperty(bool, ntp)]
        #[qproperty(QString, timezone)]
        #[qproperty(QString, about_json)]
        type Backend = super::BackendRust;

        #[qinvokable]
        fn set_wifi(self: &Backend, on: bool);
        #[qinvokable]
        fn scan(self: &Backend);
        #[qinvokable]
        fn connect_wifi(self: &Backend, ssid: &QString, password: &QString, ap: &QString);
        #[qinvokable]
        fn set_bluetooth(self: &Backend, on: bool);
        #[qinvokable]
        fn bt_connect(self: &Backend, path: &QString, connect: bool);
        #[qinvokable]
        fn set_airplane(self: &Backend, on: bool);
        #[qinvokable]
        fn set_backlight(self: &Backend, value: f64);
        #[qinvokable]
        fn set_volume_level(self: &Backend, value: f64);
        #[qinvokable]
        fn set_mute(self: &Backend, on: bool);
        #[qinvokable]
        fn set_auto_time(self: &Backend, on: bool);

        /// Something the user asked for failed (wrong Wi-Fi password, no permission…).
        #[qsignal]
        fn failed(self: Pin<&mut Backend>, message: &QString);
    }

    impl cxx_qt::Threading for Backend {}
    impl cxx_qt::Initialize for Backend {}
}

use core::pin::Pin;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;

use crate::backend::{self, Command, State};

#[derive(Default)]
pub struct BackendRust {
    wifi_enabled: bool,
    wwan_enabled: bool,
    networks_json: QString,
    bt_available: bool,
    bt_enabled: bool,
    bt_devices_json: QString,
    brightness: f64,
    battery: i32,
    charging: bool,
    battery_time: i32,
    volume: i32,
    muted: bool,
    ntp: bool,
    timezone: QString,
    about_json: QString,
    commands: Option<Sender<Command>>,
}

impl cxx_qt::Initialize for qobject::Backend {
    fn initialize(mut self: Pin<&mut Self>) {
        self.as_mut().apply(State::default());
        let (tx, rx) = mpsc::channel::<Command>();
        self.as_mut().rust_mut().commands = Some(tx);
        let qt = self.qt_thread();

        std::thread::spawn(move || {
            let conn = zbus::block_on(zbus::Connection::system()).ok();
            let mut last: Option<State> = None;
            loop {
                let state = zbus::block_on(backend::read(conn.as_ref()));
                if last.as_ref() != Some(&state) {
                    last = Some(state.clone());
                    if qt.queue(move |o| o.apply(state)).is_err() {
                        return;
                    }
                }
                match rx.recv_timeout(Duration::from_secs(3)) {
                    Ok(cmd) => {
                        if let Some(err) = zbus::block_on(backend::apply(conn.as_ref(), cmd)) {
                            let _ = qt.queue(move |mut o| o.as_mut().failed(&QString::from(&err)));
                        }
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            }
        });
    }
}

impl qobject::Backend {
    fn apply(mut self: Pin<&mut Self>, s: State) {
        let json = |v: &dyn erased::Ser| QString::from(&v.to_json());
        self.as_mut().set_wifi_enabled(s.wifi_enabled);
        self.as_mut().set_wwan_enabled(s.wwan_enabled);
        self.as_mut().set_networks_json(json(&s.networks));
        self.as_mut().set_bt_available(s.bt_available);
        self.as_mut().set_bt_enabled(s.bt_enabled);
        self.as_mut().set_bt_devices_json(json(&s.bt_devices));
        self.as_mut().set_brightness(s.brightness);
        self.as_mut().set_battery(s.battery);
        self.as_mut().set_charging(s.charging);
        self.as_mut().set_battery_time(s.battery_time as i32);
        self.as_mut().set_volume(s.volume);
        self.as_mut().set_muted(s.muted);
        self.as_mut().set_ntp(s.ntp);
        self.as_mut().set_timezone(QString::from(&s.timezone));
        self.as_mut().set_about_json(json(&s.about));
    }

    fn send(&self, cmd: Command) {
        if let Some(tx) = &self.commands {
            let _ = tx.send(cmd);
        }
    }
    fn set_wifi(&self, on: bool) {
        self.send(Command::Wifi(on));
    }
    fn scan(&self) {
        self.send(Command::Scan);
    }
    fn connect_wifi(&self, ssid: &QString, password: &QString, ap: &QString) {
        self.send(Command::Connect { ssid: ssid.to_string(), password: password.to_string(), ap: ap.to_string() });
    }
    fn set_bluetooth(&self, on: bool) {
        self.send(Command::Bluetooth(on));
    }
    fn bt_connect(&self, path: &QString, connect: bool) {
        self.send(Command::BtConnect { path: path.to_string(), connect });
    }
    fn set_airplane(&self, on: bool) {
        self.send(Command::Airplane(on));
    }
    fn set_backlight(&self, value: f64) {
        self.send(Command::Brightness(value));
    }
    fn set_volume_level(&self, value: f64) {
        self.send(Command::Volume(value));
    }
    fn set_mute(&self, on: bool) {
        self.send(Command::Mute(on));
    }
    fn set_auto_time(&self, on: bool) {
        self.send(Command::Ntp(on));
    }
}

/// Tiny helper so `apply` can serialise different list types the same way.
mod erased {
    pub trait Ser {
        fn to_json(&self) -> String;
    }
    impl<T: serde::Serialize> Ser for T {
        fn to_json(&self) -> String {
            serde_json::to_string(self).unwrap_or_else(|_| "null".into())
        }
    }
}
