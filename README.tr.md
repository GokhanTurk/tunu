<p align="center">
  <img src="assets/tunu.svg" alt="tunu" width="128">
</p>

<h1 align="center">tunu</h1>

<p align="center">
  <em>Terminalden tek satırla alarm kur; vakti gelince masaüstüne bildirim düşsün.</em>
</p>

<p align="center">
  <img alt="Linux · systemd" src="https://img.shields.io/badge/Linux%20%C2%B7%20systemd-22d3ee?style=flat-square&labelColor=0b1118">
  <img alt="built with Rust" src="https://img.shields.io/badge/Rust-38bdf8?style=flat-square&logo=rust&logoColor=white&labelColor=0b1118">
  <img alt="Türkçe · English" src="https://img.shields.io/badge/T%C3%BCrk%C3%A7e%20%C2%B7%20English-818cf8?style=flat-square&labelColor=0b1118">
  <a href="LICENSE"><img alt="lisans" src="https://img.shields.io/badge/lisans-GPL--3.0-c084fc?style=flat-square&labelColor=0b1118"></a>
</p>

<p align="center">
  <b>Türkçe</b> · <a href="README.md">English</a>
</p>

<p align="center">
  <img src="docs/tui-tr.png" alt="tunu TUI" width="880">
</p>

## Özellikler

- **Tek satırda alarm:** `tunu 10dk çay`, `tunu yarın 09:00 yedeği kontrol et`.
- **Arka planda süreç yok:** Her alarm bir systemd kullanıcı zamanlayıcısıdır.
  tunu kapalıyken de, oturum yeniden açıldığında da çalışır. Makine kapalıyken
  vakti geçen alarm açılışta çalar.
- **Bildirim:** Kendiliğinden kapanmayan kritik seviye bildirim, alarm sesi ve
  **5dk ertele** / **Tamam** düğmeleri.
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
[README.md](README.md).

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
