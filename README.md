<p align="center">
  <img src="assets/tunu.svg" alt="tunu" width="128">
</p>

<h1 align="center">tunu</h1>

<p align="center">
  <em>Terminalden tek satırla alarm kur; vakti gelince masaüstüne bildirim düşsün.</em><br>
  <em>Set a reminder from the terminal in one line; get a desktop notification when it is due.</em>
</p>

<p align="center">
  <img alt="LINUX · SYSTEMD" src="https://img.shields.io/badge/LINUX%20%C2%B7%20SYSTEMD-22d3ee?logo=linux&style=flat-square&logoColor=white&labelColor=0b1118">
  <img alt="RUST" src="https://img.shields.io/badge/RUST-38bdf8?logo=rust&style=flat-square&logoColor=white&labelColor=0b1118">
  <a href="https://ratatui.rs"><img alt="RATATUI" src="https://img.shields.io/badge/RATATUI-60a5fa?logo=ratatui&style=flat-square&logoColor=white&labelColor=0b1118"></a>
  <img alt="TÜRKÇE · ENGLISH" src="https://img.shields.io/badge/T%C3%9CRK%C3%87E%20%C2%B7%20ENGLISH-818cf8?logo=data%3Aimage%2Fsvg%2Bxml%3Bbase64%2CPHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSJ3aGl0ZSIgc3Ryb2tlLXdpZHRoPSIyIj48Y2lyY2xlIGN4PSIxMiIgY3k9IjEyIiByPSIxMCIvPjxwYXRoIGQ9Ik0yIDEyaDIwTTEyIDJjMyAzIDQgNi41IDQgMTBzLTEgNy00IDEwYy0zLTMtNC02LjUtNC0xMHMxLTcgNC0xMHoiLz48L3N2Zz4%3D&style=flat-square&logoColor=white&labelColor=0b1118">
  <a href="LICENSE"><img alt="GPL-3.0" src="https://img.shields.io/badge/GPL--3.0-c084fc?logo=gnu&style=flat-square&logoColor=white&labelColor=0b1118"></a>
</p>

<details>
<summary><b>🇹🇷 Türkçe</b></summary>

<p align="center">
  <img src="docs/tui-tr.png" alt="tunu TUI" width="880">
</p>

## Özellikler

- **Tek satırda alarm:** `tunu 10dk çay`, `tunu yarın 09:00 yedeği kontrol et`.
- **Arka planda süreç yok:** Her alarm bir systemd kullanıcı zamanlayıcısıdır.
  tunu kapalıyken de, oturum yeniden açıldığında da çalışır. Makine kapalıyken
  vakti geçen alarm açılışta çalar.
- **Bildirim:** Kendiliğinden kapanmayan kritik seviye bildirim, alarm sesi ve
  **5dk ertele** / **Süre yaz…** / **Tamam** düğmeleri. **Süre yaz…** boş bir
  kutu açar; `20dk`, `15:30`, `yarın 09:00` gibi herhangi bir zaman (istenirse
  ardından yeni mesaj) yazılır. Kutu için `kdialog` ya da `zenity` gerekir.
- **Canlı TUI:** Geri sayımlı liste, yazarken zaman önizlemesi, düzenleme ve
  onaylı silme.
- **Türkçe ve İngilizce:** Arayüz, bildirimler ve zaman sözdizimi.

## Gereksinimler

- Linux ve systemd kullanıcı oturumu (`systemctl --user`)
- `notify-send` (libnotify) ile eylem düğmelerini destekleyen bir bildirim
  sunucusu (KDE Plasma, GNOME, dunst, mako…)
- İsteğe bağlı ses için `pw-play` (PipeWire) ya da `paplay` ve
  `sound-theme-freedesktop` paketindeki `alarm-clock-elapsed.oga`
- TUI renkleri için truecolor destekleyen bir terminal
- Derlemek için Rust 1.88 veya üstü

## Kurulum

Tek satırlık kurucu (Linux x86_64; son sürümün ikilisini `~/.local/bin`
altına indirir):

```sh
curl --proto '=https' --tlsv1.2 -LsSf \
  https://github.com/GokhanTurk/tunu/releases/latest/download/tunu-installer.sh | sh
```

Cargo ile:

```sh
cargo install --locked --git https://github.com/GokhanTurk/tunu
```

Kaynaktan:

```sh
git clone https://github.com/GokhanTurk/tunu
cd tunu
cargo install --path .
```

## Güncelleme

```sh
tunu güncelle
```

`tunu güncelle`, GitHub'da daha yeni bir sürüm olup olmadığına bakar, neyi
kuracağını gösterir ve hiçbir şey yapmadan önce onay ister. tunu nasıl
kurulduysa (tek satırlık kurucu ya da `cargo install`) aynı yolla günceller
ve bekleyen alarmları yeni ikiliye taşır.

## Kullanım

Sistem dilin Türkçe değilse önce arayüzü Türkçeye al:

```sh
tunu dil tr
```

```sh
tunu 10dk raporu gönder            # 10 dakika sonra
tunu 1s30dk toplantı               # 1 saat 30 dakika sonra
tunu 45sn çay                      # 45 saniye sonra
tunu 11:30 yedeği başlat           # bugün 11:30 (geçtiyse yarın)
tunu yarın 09:00 yedeği kontrol et
tunu 28.11 14:00 sunucu bakımı     # yıl isteğe bağlı: 28.11.2026

tunu l                             # bekleyen alarmlar
tunu düzenle 3 yarın 10:00         # zamanı değiştir, mesaj aynı kalır
tunu düzenle 3 45dk yeni mesaj     # zaman ve mesaj birlikte
tunu sil 3 4                       # alarm sil
tunu güncelle                      # son sürüme güncelle (önce sorar)
tunu                               # TUI
```

Türkçe karakter yazmak zorunlu değil: `duzenle`, `yarin`, `guncelle`, `2 gun`
de aynı şekilde çalışır; büyük/küçük harf fark etmez.

Mesaj yazılmazsa "Hatırlatma" kullanılır. Kabukta `?` ve `*` gibi özel
karakter içeren mesajları tırnak içine al: `tunu 10dk 'neden çalışmıyor?'`.

### Zaman sözdizimi

| Biçim | Örnek | Anlamı |
| --- | --- | --- |
| Süre | `45sn`, `10dk`, `2s`, `3g` | şu andan itibaren |
| Birleşik süre | `1s30dk`, `1s 30dk`, `10 dk`, `1 saat 30 dakika` | parçalar toplanır |
| Saat | `11:30`, `9:05`, `23:59:30` | bugün; geçtiyse yarın |
| Gün + saat | `bugün 18:00`, `yarın 09:00` | |
| Tarih + saat | `28.11 14:00`, `28.11.2026 14:00`, `2026-11-28 14:00` | yıl yoksa ilk gelecek tarih |

Birimler: `sn`/`saniye`, `dk`/`m`/`dakika`, `s`/`sa`/`h`/`saat`, `g`/`gün`.
Tek başına `d`, dakika ile gün arasında belirsiz olduğu için kabul edilmez.

### Dil

Arayüz dili şu sırayla belirlenir: `TUNU_LANG` ortam değişkeni (`tr` ya da
`en`), kayıtlı ayar (`tunu dil tr|en` ya da TUI'de `L`), sistem dili. Zaman
sözdizimi arayüz diline uyar. İngilizcede `s` saniye, `d` gün demektir; bkz.
English bölümü.

### TUI

| Tuş | İşlev |
| --- | --- |
| `y` | yeni alarm |
| `d` / `Enter` | seçili alarmı düzenle |
| `s` / `Del` | seçili alarmı sil (`e`vet / `h`ayır onayı ister) |
| `↑` `↓` / `j` `k` | gezin |
| `L` | dili değiştir |
| `ç` / `q` / `Esc` | çık |

Yazı kutusunda `←` `→` imleci, `Ctrl+←` `Ctrl+→` kelimeleri gezer. `Home` ve
`End` satır başına ve sonuna gider. `Ctrl+W` önceki kelimeyi, `Ctrl+U` imlece
kadar olan kısmı siler.

## Nasıl çalışır

| Yol | İçerik |
| --- | --- |
| `~/.local/share/tunu/<id>` | alarmın zamanı ve mesajı |
| `~/.config/systemd/user/tunu-<id>.timer` | `OnCalendar=…`, `Persistent=true` |
| `~/.config/systemd/user/tunu-<id>.service` | `tunu _cal <id>` |
| `~/.config/tunu/lang` | kayıtlı arayüz dili |
| `~/.local/share/icons/hicolor/scalable/apps/tunu.svg` | bildirim ikonu |

Vakti gelen zamanlayıcı `tunu _cal <id>` komutunu çalıştırır. Bu komut
bildirimi gösterir, sesi çalar, erteleme seçildiyse yeni bir alarm kurar ve
kendi dosyalarını temizler. Bekleyen zamanlayıcıları systemd üzerinden de
görebilirsin:

```sh
systemctl --user list-timers 'tunu-*'
```

## Kaldırma

```sh
tunu l                  # bekleyen alarmları gör
tunu sil <id>...        # hepsini sil
rm -f ~/.local/bin/tunu    # tek satırlık kurucuyla kurulduysa
cargo uninstall tunu       # cargo install ile kurulduysa
rm -rf ~/.local/share/tunu ~/.config/tunu ~/.local/share/icons/hicolor/scalable/apps/tunu.svg
```

## Geliştirme

```sh
cargo test
cargo clippy --all-targets
```

Zaman ayrıştırıcısı (`src/zaman.rs`) saf bir fonksiyondur; "şimdi" ve dil
dışarıdan verildiği için birim testleri sisteme dokunmaz.

## Lisans

[GPL-3.0-or-later](LICENSE)

</details>

<details>
<summary><b>🇬🇧 English</b></summary>

<p align="center">
  <img src="docs/tui-en.png" alt="tunu TUI" width="880">
</p>

## Features

- **One-line alarms:** `tunu 10m tea`, `tunu tomorrow 09:00 check the backups`.
- **No background process:** every alarm is a systemd user timer. Alarms fire
  while tunu is closed and survive logouts; an alarm missed while the machine
  was off fires at the next boot.
- **Notifications:** critical urgency (stays until dismissed), alarm sound, and
  **Snooze 5m** / **Custom time…** / **OK** actions. **Custom time…** opens an
  empty box that takes any time (`20m`, `15:30`, `tomorrow 09:00`), optionally
  followed by a new message. The box needs `kdialog` or `zenity`.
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
Turkish, `s` means hours (`saat`) and `sn` means seconds; see the Türkçe
section.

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

</details>
