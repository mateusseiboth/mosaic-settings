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
        #[qproperty(QString, power_json)]
        #[qproperty(QString, cellular_json)]
        #[qproperty(QString, data_usage_json)]
        #[qproperty(QString, vpns_json)]
        #[qproperty(QString, hotspot_json)]
        #[qproperty(QString, storage_json)]
        #[qproperty(QString, account_json)]
        #[qproperty(QString, locale_json)]
        #[qproperty(QString, developer_json)]
        #[qproperty(QString, updates_json)]
        #[qproperty(QString, apps_json)]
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
        #[qinvokable]
        fn set_timezone_id(self: &Backend, id: &QString);
        #[qinvokable]
        fn set_mobile_data(self: &Backend, on: bool);
        #[qinvokable]
        fn set_roaming(self: &Backend, allow: bool);
        /// Geração mais alta do celular (2 a 5).
        #[qinvokable]
        fn set_network_mode(self: &Backend, generation: i32);
        #[qinvokable]
        fn set_vpn(self: &Backend, uuid: &QString, on: bool);
        #[qinvokable]
        fn set_hotspot(self: &Backend, on: bool, ssid: &QString, password: &QString);
        #[qinvokable]
        fn load_hotspot_password(self: &Backend);
        #[qinvokable]
        fn set_power_saver(self: &Backend, on: bool);
        #[qinvokable]
        fn scan_storage(self: &Backend);
        #[qinvokable]
        fn check_updates(self: &Backend);
        #[qinvokable]
        fn set_device_name(self: &Backend, name: &QString);
        #[qinvokable]
        fn set_real_name(self: &Backend, name: &QString);
        #[qinvokable]
        fn set_account_picture(self: &Backend, path: &QString);
        #[qinvokable]
        fn set_language(self: &Backend, code: &QString);
        #[qinvokable]
        fn set_formats(self: &Backend, code: &QString);
        #[qinvokable]
        fn set_ssh(self: &Backend, on: bool);
        #[qinvokable]
        fn launch_app(self: &Backend, id: &QString);
        /// JSON: {on, host, port}
        #[qinvokable]
        fn proxy(self: &Backend) -> QString;
        #[qinvokable]
        fn set_proxy(self: &Backend, on: bool, host: &QString, port: i32);
        #[qinvokable]
        fn set_high_contrast(self: &Backend, on: bool);
        #[qinvokable]
        fn set_screen_reader(self: &Backend, on: bool);
        /// O Orca (leitor de tela do Narrador) está instalado?
        #[qinvokable]
        fn has_screen_reader(self: &Backend) -> bool;

        /// Valor gravado em ~/.config/mosaic/<file>.ini ("" se não há).
        #[qinvokable]
        fn setting(self: &Backend, file: &QString, section: &QString, key: &QString) -> QString;
        #[qinvokable]
        fn set_setting(self: &Backend, file: &QString, section: &QString, key: &QString, value: &QString);
        /// JSON: [{code, name}]
        #[qinvokable]
        fn timezones(self: &Backend) -> QString;
        /// JSON: [{code, name}]
        #[qinvokable]
        fn locales(self: &Backend) -> QString;
        /// JSON: caminhos das fotos da pasta Imagens.
        #[qinvokable]
        fn pictures(self: &Backend) -> QString;
        /// JSON: [{path, name}]
        #[qinvokable]
        fn sounds(self: &Backend) -> QString;
        #[qinvokable]
        fn play_sound(self: &Backend, path: &QString);

        /// Something the user asked for failed (wrong Wi-Fi password, no permission…).
        #[qsignal]
        fn failed(self: Pin<&mut Backend>, message: &QString);

        /// Troca o PIN em segundo plano; responde com pinChanged.
        #[qinvokable]
        fn change_pin(self: &Backend, current: &QString, new_pin: &QString);
        /// Resultado de changePin: "" deu certo, senão o que dizer na tela.
        #[qsignal]
        fn pin_changed(self: Pin<&mut Backend>, message: &QString);

        /// JSON: [{path, name}], o telefone primeiro, depois cartões e pendrives.
        #[qinvokable]
        fn backup_destinations(self: &Backend) -> QString;
        /// Data do backup mais novo em `dest` ("08/12/2026 03:00"), ou "".
        #[qinvokable]
        fn latest_backup(self: &Backend, dest: &QString) -> QString;
        /// Faz o backup (ou restaura o mais novo) em segundo plano; responde
        /// com backupFinished("" ou o que dizer na tela).
        #[qinvokable]
        fn start_backup(self: &Backend, dest: &QString, photos: bool);
        #[qinvokable]
        fn start_restore(self: &Backend, dest: &QString);
        #[qsignal]
        fn backup_finished(self: Pin<&mut Backend>, message: &QString);
    }

    impl cxx_qt::Threading for Backend {}
    impl cxx_qt::Initialize for Backend {}
}

use core::pin::Pin;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;

use crate::backend::{self, apps, backup, config, desktop, locale, pin, Command, Jobs, State};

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
    power_json: QString,
    cellular_json: QString,
    data_usage_json: QString,
    vpns_json: QString,
    hotspot_json: QString,
    storage_json: QString,
    account_json: QString,
    locale_json: QString,
    developer_json: QString,
    updates_json: QString,
    apps_json: QString,
    commands: Option<Sender<Command>>,
}

impl cxx_qt::Initialize for qobject::Backend {
    fn initialize(mut self: Pin<&mut Self>) {
        self.as_mut().apply(State::default());
        let (tx, rx) = mpsc::channel::<Command>();
        let jobs = Jobs::new(tx.clone());
        self.as_mut().rust_mut().commands = Some(tx);
        let qt = self.qt_thread();

        std::thread::spawn(move || {
            let conn = zbus::block_on(zbus::Connection::system()).ok();
            jobs.load_apps();
            let mut last: Option<State> = None;
            loop {
                let state = zbus::block_on(backend::read(conn.as_ref(), &jobs));
                if last.as_ref() != Some(&state) {
                    last = Some(state.clone());
                    if qt.queue(move |o| o.apply(state)).is_err() {
                        return;
                    }
                }
                match rx.recv_timeout(Duration::from_secs(3)) {
                    Ok(cmd) => {
                        if let Some(err) = zbus::block_on(backend::apply(conn.as_ref(), cmd, &jobs)) {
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

fn to_json(value: &impl serde::Serialize) -> QString {
    QString::from(&serde_json::to_string(value).unwrap_or_else(|_| "null".into()))
}

impl qobject::Backend {
    fn apply(mut self: Pin<&mut Self>, s: State) {
        self.as_mut().set_wifi_enabled(s.wifi_enabled);
        self.as_mut().set_wwan_enabled(s.wwan_enabled);
        self.as_mut().set_networks_json(to_json(&s.networks));
        self.as_mut().set_bt_available(s.bt_available);
        self.as_mut().set_bt_enabled(s.bt_enabled);
        self.as_mut().set_bt_devices_json(to_json(&s.bt_devices));
        self.as_mut().set_brightness(s.brightness);
        self.as_mut().set_battery(s.battery);
        self.as_mut().set_charging(s.charging);
        self.as_mut().set_battery_time(s.battery_time as i32);
        self.as_mut().set_volume(s.volume);
        self.as_mut().set_muted(s.muted);
        self.as_mut().set_ntp(s.ntp);
        self.as_mut().set_timezone(QString::from(&s.timezone));
        self.as_mut().set_about_json(to_json(&s.about));
        self.as_mut().set_power_json(to_json(&s.power));
        self.as_mut().set_cellular_json(to_json(&s.cellular));
        self.as_mut().set_data_usage_json(to_json(&s.data_usage));
        self.as_mut().set_vpns_json(to_json(&s.vpns));
        self.as_mut().set_hotspot_json(to_json(&s.hotspot));
        self.as_mut().set_storage_json(to_json(&s.storage));
        self.as_mut().set_account_json(to_json(&s.account));
        self.as_mut().set_locale_json(to_json(&s.locale));
        self.as_mut().set_developer_json(to_json(&s.developer));
        self.as_mut().set_updates_json(to_json(&s.updates));
        self.as_mut().set_apps_json(to_json(&s.apps));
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
    fn set_timezone_id(&self, id: &QString) {
        self.send(Command::Timezone(id.to_string()));
    }
    fn set_mobile_data(&self, on: bool) {
        self.send(Command::MobileData(on));
    }
    fn set_roaming(&self, allow: bool) {
        self.send(Command::Roaming(allow));
    }
    fn set_network_mode(&self, generation: i32) {
        self.send(Command::NetworkMode(generation.clamp(2, 5) as u8));
    }
    fn set_vpn(&self, uuid: &QString, on: bool) {
        self.send(Command::Vpn { uuid: uuid.to_string(), on });
    }
    fn set_hotspot(&self, on: bool, ssid: &QString, password: &QString) {
        self.send(Command::Hotspot { on, ssid: ssid.to_string(), password: password.to_string() });
    }
    fn load_hotspot_password(&self) {
        self.send(Command::LoadHotspotPassword);
    }
    fn set_power_saver(&self, on: bool) {
        self.send(Command::PowerSaver(on));
    }
    fn scan_storage(&self) {
        self.send(Command::ScanStorage);
    }
    fn check_updates(&self) {
        self.send(Command::CheckUpdates);
    }
    fn set_device_name(&self, name: &QString) {
        self.send(Command::DeviceName(name.to_string()));
    }
    fn set_real_name(&self, name: &QString) {
        self.send(Command::RealName(name.to_string()));
    }
    fn set_account_picture(&self, path: &QString) {
        self.send(Command::AccountPicture(path.to_string()));
    }
    fn set_language(&self, code: &QString) {
        self.send(Command::Language(code.to_string()));
    }
    fn set_formats(&self, code: &QString) {
        self.send(Command::Formats(code.to_string()));
    }
    fn set_ssh(&self, on: bool) {
        self.send(Command::Ssh(on));
    }
    fn launch_app(&self, id: &QString) {
        self.send(Command::LaunchApp(id.to_string()));
    }
    fn proxy(&self) -> QString {
        let proxy = if backend::is_demo() { desktop::Proxy::default() } else { desktop::read_proxy() };
        to_json(&proxy)
    }
    fn set_proxy(&self, on: bool, host: &QString, port: i32) {
        let port = u16::try_from(port).unwrap_or(0);
        self.send(Command::Proxy(desktop::Proxy { on, host: host.to_string().trim().to_string(), port }));
    }
    fn set_high_contrast(&self, on: bool) {
        self.send(Command::HighContrast(on));
    }
    fn set_screen_reader(&self, on: bool) {
        self.send(Command::ScreenReader(on));
    }
    fn has_screen_reader(&self) -> bool {
        desktop::has_screen_reader()
    }
    fn backup_destinations(&self) -> QString {
        to_json(&backup::list_destinations())
    }
    fn latest_backup(&self, dest: &QString) -> QString {
        QString::from(&backup::latest_description(&dest.to_string()))
    }
    fn start_backup(&self, dest: &QString, photos: bool) {
        let dest = dest.to_string();
        self.in_background(move || {
            backup::run_now(&dest, photos).map(|_| ()).map_err(|e| {
                eprintln!("mosaic-settings: backup: {e}");
                "Não foi possível fazer o backup. Verifique o espaço livre e tente novamente."
            })
        });
    }
    fn start_restore(&self, dest: &QString) {
        let dest = dest.to_string();
        self.in_background(move || {
            backup::restore_latest(&dest).map_err(|e| {
                eprintln!("mosaic-settings: restaurar: {e}");
                "Não foi possível restaurar o backup. Tente novamente."
            })
        });
    }
    fn in_background(&self, work: impl FnOnce() -> Result<(), &'static str> + Send + 'static) {
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let message = if backend::is_demo() { "" } else { work().err().unwrap_or("") };
            let _ = qt.queue(move |mut o| o.as_mut().backup_finished(&QString::from(message)));
        });
    }
    fn change_pin(&self, current: &QString, new_pin: &QString) {
        let (current, new_pin) = (current.to_string(), new_pin.to_string());
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let message = if backend::is_demo() {
                String::new()
            } else {
                pin::change_pin(&current, &new_pin).err().map(|e| e.message().to_string()).unwrap_or_default()
            };
            let _ = qt.queue(move |mut o| o.as_mut().pin_changed(&QString::from(&message)));
        });
    }

    // Leituras rápidas, feitas na hora (arquivos locais e comandos curtos).

    fn setting(&self, file: &QString, section: &QString, key: &QString) -> QString {
        QString::from(&config::read_setting(&file.to_string(), &section.to_string(), &key.to_string()))
    }
    fn set_setting(&self, file: &QString, section: &QString, key: &QString, value: &QString) {
        if backend::is_demo() {
            return;
        }
        let written = config::write_setting(&file.to_string(), &section.to_string(), &key.to_string(), &value.to_string());
        if let Err(e) = written {
            eprintln!("mosaic-settings: {file}: {e}");
        }
    }
    fn timezones(&self) -> QString {
        to_json(&locale::list_timezones())
    }
    fn locales(&self) -> QString {
        to_json(&locale::list_locales())
    }
    fn pictures(&self) -> QString {
        let list = if backend::is_demo() { vec![] } else { apps::list_pictures() };
        to_json(&list)
    }
    fn sounds(&self) -> QString {
        to_json(&apps::list_sounds())
    }
    fn play_sound(&self, path: &QString) {
        apps::play_sound(&path.to_string());
    }
}
