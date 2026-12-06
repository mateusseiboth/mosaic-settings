# mosaic-settings

The Settings app of **Mosaic**, a Linux phone shell with the look of Windows Phone 8.1 / 10 Mobile. It changes the real system: Wi-Fi, Bluetooth, brightness, sound, time, and the accent colour every Mosaic app shares.

| Home | Category | Wi-Fi |
|---|---|---|
| ![Home](docs/screenshots/home.png) | ![System](docs/screenshots/system.png) | ![Wi-Fi](docs/screenshots/wifi.png) |

| Colours | Battery | About | Bluetooth |
|---|---|---|---|
| ![Colours](docs/screenshots/colors.png) | ![Battery](docs/screenshots/battery.png) | ![About](docs/screenshots/about.png) | ![Bluetooth](docs/screenshots/bluetooth.png) |

(Screenshots use demo data, `MOSAIC_SETTINGS_DEMO=1`.)

## Pages

| Category | Page | Backed by |
|---|---|---|
| Sistema | Tela (brightness) | sysfs backlight, logind `SetBrightness` |
| | Bateria | UPower |
| | Armazenamento | `df` |
| | Sobre | os-release, device tree / DMI, `/proc` |
| Dispositivos | Bluetooth: on/off, paired devices, connect/disconnect | BlueZ |
| Rede e sem fio | Wi-Fi: on/off, networks, connect (saved, open, or with password) | NetworkManager |
| | Modo avião | NetworkManager, BlueZ |
| Personalização | Cores: the 20 accent colours, applied live to every Mosaic app | `~/.config/mosaic/theme.ini` |
| | Sons: volume, silent | WirePlumber (`wpctl`) |
| Hora e idioma | Data e hora: automatic time, time zone | systemd-timedated |

The home page has the "Localizar uma configuração" search box over all pages.

Part of Mosaic — see [mosaic-shell](https://github.com/mateusseiboth/mosaic-shell), [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls) and [mosaic-greeter](https://github.com/mateusseiboth/mosaic-greeter).

## Building

Needs Rust, Qt 6 (Base, Declarative) and [mosaic-controls](https://github.com/mateusseiboth/mosaic-controls) next to this repository:

```sh
git clone https://github.com/mateusseiboth/mosaic-controls
git clone https://github.com/mateusseiboth/mosaic-settings
cd mosaic-settings
cargo run                         # the real system
MOSAIC_SETTINGS_DEMO=1 cargo run  # made-up data, changes nothing
```

Install `target/release/mosaic-settings` in `PATH` and `dist/org.mosaic.Settings.desktop` in `/usr/share/applications`; the shell's "Todas as configurações" opens it.

## Not affiliated with Microsoft

Independent project inspired by the Windows Phone design; not affiliated with or endorsed by Microsoft. Windows Phone is a trademark of Microsoft Corporation.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
