# mosaic-settings

The Settings app of **Mosaic**, a Linux phone shell with the look of Windows Phone 8.1 / 10 Mobile. It has every category of the Windows 10 Mobile Settings and changes the real system where Linux allows it: Wi-Fi, mobile data, Bluetooth, hotspot, VPN, brightness, battery saver, sound, time, language, the phone name, the account, and the settings the shell shares with it.

| Home | Category | Wi-Fi |
|---|---|---|
| ![Home](docs/screenshots/home.png) | ![System](docs/screenshots/system.png) | ![Wi-Fi](docs/screenshots/wifi.png) |

| Colours | Battery | About | Bluetooth |
|---|---|---|---|
| ![Colours](docs/screenshots/colors.png) | ![Battery](docs/screenshots/battery.png) | ![About](docs/screenshots/about.png) | ![Bluetooth](docs/screenshots/bluetooth.png) |

(Screenshots use demo data, `MOSAIC_SETTINGS_DEMO=1`.)

## Pages

The home page lists the categories in the Windows 10 Mobile order, with the "Localizar uma configuração" search box over every page. Each category opens the list of its pages.

| Category | Page | Backed by |
|---|---|---|
| Sistema | Tela: brightness, automatic brightness (only with a light sensor), screen timeout | sysfs backlight, logind `SetBrightness`, IIO, `shell.ini` |
| | Luz noturna: on/off, strength, schedule | `shell.ini` |
| | Notificações e ações: quick actions (hold and drag to reorder, add/remove), notifications on the lock screen, apps allowed to notify | `shell.ini`, `notifications.ini` |
| | Mensagens: opens the Messaging app | `.desktop` file |
| | Economia de bateria: charge, time left, battery saver, turn on automatically below 20% | UPower, power-profiles-daemon, `shell.ini` |
| | Armazenamento: used/free space and the size of each user folder | `statvfs`, `user-dirs.dirs` |
| | Modo de condução: turns on with the car's Bluetooth; ignore texts and calls, automatic reply, read texts aloud | `shell.ini` (the shell does the rest) |
| | Sobre: model, system, kernel, CPU, memory, storage, Mosaic version, editable phone name | os-release, device tree / DMI, `/proc`, hostnamed |
| Dispositivos | Bluetooth: on/off, paired devices, connect/disconnect | BlueZ |
| | Teclado: active layouts, typing options | `shell.ini` |
| | Rotação de tela: rotation lock | `shell.ini` |
| | Conexão USB | not available |
| Rede e sem fio | Celular e SIM: mobile data, roaming, highest connection speed, SIM status | NetworkManager, ModemManager, `nmcli` |
| | Wi-Fi: on/off, networks, connect (saved, open, or with password) | NetworkManager |
| | Modo avião | NetworkManager, BlueZ |
| | Uso de dados: bytes per network type since boot | `/sys/class/net/*/statistics` |
| | Hotspot móvel: share the connection over Wi-Fi, name and password | NetworkManager, `nmcli` |
| | VPN: saved VPN and WireGuard connections, connect/disconnect | NetworkManager |
| | Proxy: one server for HTTP and HTTPS | gsettings `org.gnome.system.proxy` |
| Personalização | Início: background photo, "mostrar mais blocos" | `shell.ini` |
| | Cores: dark/light theme, the 20 accent colours (applied live to every Mosaic app) | `theme.ini` |
| | Sons: volume, silent, ringtone, notification sound, system sounds | WirePlumber (`wpctl`), `pw-play`, `shell.ini` |
| | Tela de bloqueio: background photo, app with detailed status | `shell.ini` |
| Contas | Sua conta: name and picture | AccountsService |
| | Opções de entrada: change the PIN (the user's password) | `passwd` run in a pseudo-terminal |
| Hora e idioma | Data e hora: automatic time, time zone, 24-hour clock | timedated, `shell.ini` |
| | Região: country, regional format with examples | localed, `shell.ini` |
| | Idioma: phone language | localed |
| | Teclado | same page as Dispositivos > Teclado |
| | Fala: voice and speed for reading aloud, with a sample | Qt TextToSpeech (speech-dispatcher, flite), `shell.ini` |
| Facilidade de acesso | Narrador: the Orca screen reader on/off | gsettings, `orca` |
| | Lupa: two-finger double tap zooms the whole screen | `shell.ini` |
| | Alto contraste: black and white in every Mosaic app and GTK | `theme.ini`, gsettings |
| | Legendas ocultas: show captions, text size, dark background | `shell.ini` (read by Vídeos) |
| | Mais opções: text size | `shell.ini` |
| Privacidade | Localização, Câmera, Microfone, Contatos, Calendário: global switch and per-app switches | `privacy.ini` (stored only) |
| Atualização e segurança | Atualização do telefone: checks for new packages (lists them, installs nothing, no root) | `checkupdates`, `dnf check-update` or `pacman -Qu` |
| | Backup: settings and app data (and photos if chosen) to the phone, an SD card or a USB drive, keeps the last three; automatic every night at 3:00; restore | `tar`, `shell.ini`, `mosaic-settings --backup` |
| | Para desenvolvedores: SSH on/off and the addresses to connect to | systemd (`sshd.service`/`ssh.service`), `ip` |

Pages for features Linux does not offer here show their switches disabled with "Não disponível neste telefone."

## Settings shared with the shell

Settings writes plain INI files in `~/.config/mosaic/` (`$XDG_CONFIG_HOME/mosaic`): `[section]` headers and `key=value` lines, the format QSettings reads, so the shell can keep using `Settings`/QSettings on the same files. Booleans are `true`/`false`; lists are comma-separated (`a,b,c`; readers must accept spaces after the commas, which is how QSettings rewrites them). Settings changes only the key it is writing and keeps everything else in the file.

The shell already reads `screen_timeout`, `quiet` and `accent`. **The keys below are new: the shell has to start reading them** for the setting to take effect.

`shell.ini`, section `[shell]`:

| Key | Values | Default | Page |
|---|---|---|---|
| `auto_brightness` | `true`/`false` | `false` | Tela |
| `night_light` | `true`/`false` | `false` | Luz noturna |
| `night_light_strength` | `10` to `100` (percent) | `50` | Luz noturna |
| `night_light_schedule` | `true`/`false` | `false` | Luz noturna |
| `night_light_start`, `night_light_end` | `HH:MM`, 30-minute steps | `21:00`, `07:00` | Luz noturna |
| `quick_actions` | ordered list of action ids (see below); only these show in the Action Center | all, in the order below | Notificações e ações |
| `lock_notifications` | `true`/`false` | `true` | Notificações e ações |
| `battery_saver` | `true`/`false` (the profile is also switched through power-profiles-daemon when present) | `false` | Economia de bateria |
| `battery_saver_auto` | `true`/`false`: turn the saver on below 20% | `true` | Economia de bateria |
| `keyboard_layouts` | list of `pt_BR`, `en_US`; empty = the system language only | empty | Teclado |
| `keyboard_prediction` | `true`/`false` | `true` | Teclado |
| `keyboard_capitalize` | `true`/`false`: first letter of a sentence in upper case | `true` | Teclado |
| `keyboard_double_space_period` | `true`/`false` | `true` | Teclado |
| `keyboard_sound` | `true`/`false` | `true` | Teclado, Sons |
| `keyboard_word_flow` | `true`/`false`: slide across the letters to type | `true` | Teclado |
| `rotation_lock` | `true`/`false` (same as the Action Center toggle) | `false` | Rotação de tela |
| `start_background` | absolute path of an image, empty = none | empty | Início |
| `start_columns` | columns of small tiles: `4` (normal) or `6` ("mostrar mais blocos", three medium tiles across) | `4` | Início |
| `lock_background` | absolute path of an image, empty = none | empty | Tela de bloqueio |
| `lock_detailed_status` | desktop id of an app (`org.mosaic.Messaging`), empty = none | empty | Tela de bloqueio |
| `glance` | `true` / `false`: a dim clock while the screen is off; double tap wakes | `false` | Tela de bloqueio |
| `ringtone`, `notification_sound` | absolute path of a sound file, empty = none | empty | Sons |
| `lock_sound` | `true`/`false` | `true` | Sons |
| `clock_24h` | `true`/`false` | `true` | Data e hora |
| `country` | ISO 3166 code (`BR`) | `BR` | Região |
| `text_scale` | `100` to `200` (percent, steps of 10) | `100` | Mais opções |
| `magnifier` | `true`/`false` | `false` | Lupa |
| `narrator` | `true`/`false` (the shell starts Orca at login when on) | `false` | Narrador |
| `captions`, `captions_background` | `true`/`false` | `true` | Legendas ocultas |
| `captions_size` | `100`, `150`, `200` (percent) | `100` | Legendas ocultas |
| `speech_voice` | voice name as Qt TextToSpeech lists it, empty = default | empty | Fala |
| `speech_rate` | `-5` to `5` | `0` | Fala |
| `backup_auto`, `backup_photos` | `true`/`false` | `false` | Backup |
| `backup_destination` | folder for the backups, empty = `~/Backup` | empty | Backup |
| `driving_mode` | `true`/`false` | `false` | Modo de condução |
| `driving_device` | BlueZ object path of the car (`/org/bluez/hci0/dev_…`) | empty | Modo de condução |
| `driving_ignore_texts`, `driving_ignore_calls` | `true`/`false` | `true`, `false` | Modo de condução |
| `driving_reply` | `none`, `texts`, `calls`, `both` | `texts` | Modo de condução |
| `driving_reply_text` | the automatic reply | "Estou dirigindo. Respondo assim que puder." | Modo de condução |
| `driving_read_aloud` | `true`/`false` | `false` | Modo de condução |

Quick action ids: `wifi`, `bluetooth`, `airplane`, `rotation`, `mute`, `camera`, `flashlight`, `cellular`, `quiet`, `location`, `hotspot`, `battery_saver`, `settings`, `lock` (the Action Center's current order).

`theme.ini`, section `[theme]`: `background` = `dark` or `light` (default `dark`) and `high_contrast` = `true`/`false` (default `false`), next to the existing `accent`.

`notifications.ini`, section `[apps]`: `<desktop id>=false` for an app whose notifications should not show (no key = allowed). The shell matches it against the notification's `desktop-entry` hint.

`privacy.ini`, one section per permission (`[location]`, `[camera]`, `[microphone]`, `[contacts]`, `[calendar]`): `enabled=true|false` for the global switch, and `<desktop id>=false` per app (no key = allowed). Nothing enforces these yet; they are there for the apps and portals to read.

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

At run time it talks over D-Bus to NetworkManager, ModemManager, BlueZ, UPower, power-profiles-daemon, logind, timedated, localed, hostnamed, AccountsService and systemd (each one optional: a missing service only hides or disables its controls), and calls `wpctl`, `pw-play`, `nmcli`, `ip`, `locale`, `timedatectl` and, for updates, `checkupdates` (pacman-contrib), `dnf` or `pacman`.

Install `target/release/mosaic-settings` in `PATH` and `dist/org.mosaic.Settings.desktop` in `/usr/share/applications`; the shell's "Todas as configurações" opens it.

## Not affiliated with Microsoft

Independent project inspired by the Windows Phone design; not affiliated with or endorsed by Microsoft. Windows Phone is a trademark of Microsoft Corporation.

## License

GPL-3.0-or-later. See [LICENSE](LICENSE).
