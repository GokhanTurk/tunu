<p align="center">
  <img src="assets/tunu.svg" alt="tunu" width="128">
</p>

<h1 align="center">tunu</h1>

<p align="center">
  <em>Set a reminder from the terminal in one line; get a desktop notification when it is due.</em>
</p>

<p align="center">
  <img alt="Linux · systemd" src="https://img.shields.io/badge/Linux%20%C2%B7%20systemd-22d3ee?style=flat-square&labelColor=0b1118">
  <img alt="built with Rust" src="https://img.shields.io/badge/Rust-38bdf8?style=flat-square&logo=rust&logoColor=white&labelColor=0b1118">
  <img alt="Türkçe · English" src="https://img.shields.io/badge/T%C3%BCrk%C3%A7e%20%C2%B7%20English-818cf8?style=flat-square&labelColor=0b1118">
  <a href="LICENSE"><img alt="license" src="https://img.shields.io/badge/license-GPL--3.0-c084fc?style=flat-square&labelColor=0b1118"></a>
</p>

<p align="center">
  <a href="README.tr.md">Türkçe</a> · <b>English</b>
</p>

<p align="center">
  <img src="docs/tui-en.png" alt="tunu TUI" width="880">
</p>

## Features

- **One-line alarms:** `tunu 10m tea`, `tunu tomorrow 09:00 check the backups`.
- **No background process:** every alarm is a systemd user timer. Alarms fire
  while tunu is closed and survive logouts; an alarm missed while the machine
  was off fires at the next boot.
- **Notifications:** critical urgency (stays until dismissed), alarm sound, and
  **Snooze 5m** / **OK** actions.
- **Live TUI:** countdown list, live preview while typing, in-place editing and
  delete confirmation.
- **Turkish and English:** interface, notifications and time syntax.

## Requirements

- Linux with a systemd user session (`systemctl --user`)
- `notify-send` (libnotify) and a notification server that supports actions
  (KDE Plasma, GNOME, dunst, mako, …)
- Optional sound: `pw-play` (PipeWire) or `paplay`, plus `alarm-clock-elapsed.oga`
  from `sound-theme-freedesktop`
- A truecolor terminal for the TUI
- Rust 1.88 or newer to build

## Installation

One-line installer (Linux x86_64; downloads the latest release binary into
`~/.local/bin`):

```sh
curl --proto '=https' --tlsv1.2 -LsSf \
  https://github.com/GokhanTurk/tunu/releases/latest/download/tunu-installer.sh | sh
```

With Cargo:

```sh
cargo install --locked --git https://github.com/GokhanTurk/tunu
```

From source:

```sh
git clone https://github.com/GokhanTurk/tunu
cd tunu
cargo install --path .
```

## Updating

```sh
tunu update
```

`tunu update` checks GitHub for a newer release, shows what it will install
and asks for confirmation before doing anything. It updates the same way tunu
was installed (one-line installer or `cargo install`) and moves pending alarms
to the new binary.

## Usage

```sh
tunu 10m send the report           # in 10 minutes
tunu 1h30m meeting                 # in 1 hour 30 minutes
tunu 45s tea                       # in 45 seconds
tunu 11:30 start the backup        # today at 11:30 (tomorrow if it has passed)
tunu tomorrow 09:00 check the backups
tunu 28.11 14:00 maintenance       # day.month, year optional (28.11.2026)
tunu 2026-11-28 14:00 maintenance  # ISO date

tunu ls                            # pending alarms
tunu edit 3 tomorrow 10:00         # change the time, keep the message
tunu edit 3 45m new message        # change both
tunu rm 3 4                        # delete alarms
tunu lang tr                       # switch the interface to Turkish
tunu update                        # update to the latest release (asks first)
tunu                               # TUI
```

Without a message, "Reminder" is used. Quote messages that contain shell
special characters such as `?` or `*`: `tunu 10m 'why is it failing?'`.

### Time syntax

| Form | Examples | Meaning |
| --- | --- | --- |
| Duration | `45s`, `10m`, `2h`, `3d` | from now |
| Combined | `1h30m`, `1h 30m`, `10 min`, `1 hour 30 minutes` | parts are added up |
| Time of day | `11:30`, `9:05`, `23:59:30` | today, or tomorrow if it has passed |
| Day + time | `today 18:00`, `tomorrow 09:00` | |
| Date + time | `28.11 14:00`, `28.11.2026 14:00`, `2026-11-28 14:00` | without a year: the next such date |

Units: `s`/`sec`, `m`/`min`, `h`/`hr`, `d`/`day` (plural forms work too).

### Language

The interface language is chosen in this order: the `TUNU_LANG` environment
variable (`en` or `tr`), the saved setting (`tunu lang en|tr`, or `L` in the
TUI), then the system locale. Time syntax follows the interface language. In
Turkish, `s` means hours (`saat`) and `sn` means seconds; see
[README.tr.md](README.tr.md).

### TUI

| Key | Action |
| --- | --- |
| `n` | new alarm |
| `e` / `Enter` | edit the selected alarm |
| `d` / `Del` | delete the selected alarm (asks `y`/`n`) |
| `↑` `↓` / `j` `k` | move |
| `L` | switch language |
| `q` / `Esc` | quit |

In the input box, `←` `→` move the cursor and `Ctrl+←` `Ctrl+→` move by word.
`Home` and `End` jump to the start and end. `Ctrl+W` deletes the previous word
and `Ctrl+U` deletes up to the cursor.

## How it works

| Path | Contents |
| --- | --- |
| `~/.local/share/tunu/<id>` | the alarm's time and message |
| `~/.config/systemd/user/tunu-<id>.timer` | `OnCalendar=…`, `Persistent=true` |
| `~/.config/systemd/user/tunu-<id>.service` | `tunu _cal <id>` |
| `~/.config/tunu/lang` | saved interface language |
| `~/.local/share/icons/hicolor/scalable/apps/tunu.svg` | notification icon |

When a timer fires it runs `tunu _cal <id>`, which shows the notification,
plays the sound, sets a new alarm if snooze was chosen and removes its own
files. Pending timers are also visible through systemd:

```sh
systemctl --user list-timers 'tunu-*'
```

## Uninstall

```sh
tunu ls                 # review pending alarms
tunu rm <id>...         # delete them
rm -f ~/.local/bin/tunu    # one-line installer
cargo uninstall tunu       # cargo install
rm -rf ~/.local/share/tunu ~/.config/tunu ~/.local/share/icons/hicolor/scalable/apps/tunu.svg
```

## Development

```sh
cargo test
cargo clippy --all-targets
```

The time parser (`src/zaman.rs`) is a pure function: the current time and the
language are passed in, so its unit tests never touch the system.

## License

[GPL-3.0-or-later](LICENSE)
