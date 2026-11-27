mod alarm;
mod dil;
mod girdi;
mod guncelle;
mod sanat;
mod tui;
mod zaman;

use std::process::ExitCode;

use chrono::{Local, NaiveDateTime};

use crate::dil::{Dil, dil, katla, t};

const YARDIM_TR: &str = "\
tunu — terminalden hatırlatıcı

  tunu 10dk raporu gönder            10 dakika sonra
  tunu 1s30dk toplantı               1 saat 30 dakika sonra
  tunu 11:30 yedeği başlat           bugün 11:30 (geçtiyse yarın)
  tunu yarın 09:00 yedeği kontrol et
  tunu 28.11 14:00 sunucu bakımı     yıl isteğe bağlı: 28.11.2026

  tunu l                             bekleyen alarmlar
  tunu düzenle <id> <zaman> [mesaj]  zamanı/mesajı değiştir (mesaj yoksa eskisi kalır)
  tunu sil <id>...                   alarm sil
  tunu dil [tr|en]                   arayüz dili
  tunu güncelle                      yeni sürümü denetle ve (onayla) kur
  tunu                               TUI

Birimler: sn saniye · dk/m dakika · s/sa/h saat · g gün
Türkçe karakter şart değil: duzenle, yarin, guncelle de çalışır.";

const YARDIM_EN: &str = "\
tunu — reminders from the terminal

  tunu 10m send the report           in 10 minutes
  tunu 1h30m meeting                 in 1 hour 30 minutes
  tunu 11:30 start the backup        today at 11:30 (tomorrow if it has passed)
  tunu tomorrow 09:00 check backups
  tunu 28.11 14:00 maintenance       day.month, year optional; or 2026-11-28

  tunu ls                            pending alarms
  tunu edit <id> <time> [message]    change time/message (keeps message if omitted)
  tunu rm <id>...                    delete alarms
  tunu lang [en|tr]                  interface language
  tunu update                        check for a new release and install it (asks first)
  tunu                               TUI

Units: s seconds · m/min minutes · h hours · d days";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Alt komutlar ASCII'ye katlanarak eşlenir: `düzenle` = `duzenle` = `DÜZENLE`.
    let komut = args.first().map(|a| katla(a));
    let sonuc = match komut.as_deref() {
        None => tui::calistir(),
        Some("l" | "ls" | "liste" | "list") => {
            listele();
            Ok(())
        }
        Some("sil" | "rm" | "del" | "delete") => sil(&args[1..]),
        Some("duzenle" | "ed" | "edit") => duzenle(&args[1..]),
        Some("dil" | "lang") => dil_komutu(args.get(1)),
        Some("guncelle" | "update") => guncelle::calistir(),
        Some("_onar") => alarm::onar().map(|_| ()),
        Some("_cal") => args
            .get(1)
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| "_cal <id>".to_string())
            .and_then(alarm::cal),
        Some("-h" | "--help" | "yardim" | "help") => {
            println!("{}", t(YARDIM_TR, YARDIM_EN));
            Ok(())
        }
        Some("-V" | "--version") => {
            println!("tunu {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some(_) => ekle(&args.join(" ")),
    };
    match sonuc {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("tunu: {e}");
            ExitCode::FAILURE
        }
    }
}

fn ozet_yaz(kayit: &alarm::Alarm, not: Option<String>, ne: &str, simdi: NaiveDateTime) {
    let d = dil();
    let kalan = zaman::kalan_metin(zaman::kalan_sn(kayit.zaman, simdi), d);
    println!(
        "#{} {ne}· {} ({}) · {}",
        kayit.id,
        zaman::goster(kayit.zaman, simdi, d),
        dm!(d, format!("{kalan} sonra"), format!("in {kalan}")),
        kayit.mesaj
    );
    if let Some(n) = not {
        println!("  ({n})");
    }
}

fn ekle(girdi: &str) -> Result<(), String> {
    let simdi = Local::now().naive_local();
    let a = zaman::ayristir(girdi, simdi, dil())?;
    let kayit = alarm::ekle(a.zaman, &a.mesaj)?;
    ozet_yaz(&kayit, a.not, "", simdi);
    Ok(())
}

fn listele() {
    let liste = alarm::liste();
    if liste.is_empty() {
        println!("{}", t("Bekleyen alarm yok.", "No pending alarms."));
        return;
    }
    let simdi = Local::now().naive_local();
    let d = dil();
    let satirlar: Vec<[String; 4]> = liste
        .iter()
        .map(|a| {
            [
                format!("#{}", a.id),
                zaman::goster(a.zaman, simdi, d),
                zaman::kalan_metin(zaman::kalan_sn(a.zaman, simdi), d),
                a.mesaj.clone(),
            ]
        })
        .collect();
    let genislik = |i: usize| {
        satirlar
            .iter()
            .map(|s| s[i].chars().count())
            .max()
            .unwrap_or(0)
    };
    let (g0, g1, g2) = (genislik(0), genislik(1), genislik(2));
    for [id, z, k, m] in &satirlar {
        println!("{id:<g0$}  {z:<g1$}  {k:>g2$}  {m}");
    }
}

fn id_ayristir(s: &str) -> Result<u32, String> {
    s.trim_start_matches('#').parse().map_err(|_| {
        dm!(
            dil(),
            format!("`{s}` geçerli bir id değil"),
            format!("`{s}` is not a valid id")
        )
    })
}

fn duzenle(args: &[String]) -> Result<(), String> {
    let (Some(id), true) = (args.first(), args.len() >= 2) else {
        return Err(t(
            "kullanım: tunu düzenle <id> <zaman> [mesaj]",
            "usage: tunu edit <id> <time> [message]",
        )
        .into());
    };
    let id = id_ayristir(id)?;
    let simdi = Local::now().naive_local();
    let (k, not) = alarm::duzenle(id, &args[1..].join(" "), simdi)?;
    ozet_yaz(&k, not, t("güncellendi ", "updated "), simdi);
    Ok(())
}

fn sil(idler: &[String]) -> Result<(), String> {
    if idler.is_empty() {
        return Err(t(
            "silinecek alarmın id'si gerekli: tunu sil 3",
            "an alarm id is required: tunu rm 3",
        )
        .into());
    }
    let mut hata = None;
    for s in idler {
        match id_ayristir(s).and_then(|id| alarm::sil(id).map(|_| id)) {
            Ok(id) => println!("#{id} {}", t("silindi", "deleted")),
            Err(e) => {
                eprintln!("tunu: {e}");
                hata = Some(
                    t(
                        "bazı alarmlar silinemedi",
                        "some alarms could not be deleted",
                    )
                    .to_string(),
                );
            }
        }
    }
    hata.map_or(Ok(()), Err)
}

fn dil_komutu(arg: Option<&String>) -> Result<(), String> {
    match arg {
        None => {
            println!("{}", dil().kod());
            Ok(())
        }
        Some(s) => {
            let d = Dil::ayristir(s).ok_or_else(|| {
                t(
                    "dil `tr` ya da `en` olmalı",
                    "language must be `tr` or `en`",
                )
                .to_string()
            })?;
            dil::kaydet(d)?;
            println!(
                "{}",
                dm!(d, "Arayüz dili: Türkçe", "Interface language: English")
            );
            Ok(())
        }
    }
}
