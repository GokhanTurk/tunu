//! Zaman ayrıştırıcı: CLI ve TUI aynı fonksiyonu kullanır.
//!
//! Türkçe: `10dk`, `1s30dk`, `10 dk`, `11:30`, `yarın 09:00`, `28.11 14:00`.
//! English: `10m`, `1h30m`, `10 min`, `11:30`, `tomorrow 09:00`, `28.11 14:00`.
//! Her iki dilde: `bugün`/`today`, `yarın`/`tomorrow`, `GG.AA[.YYYY]`,
//! `YYYY-AA-GG`. Birimler dile göre değişir (`s` Türkçede saat, İngilizcede
//! saniye). "Şimdi" ve dil dışarıdan verilir; fonksiyonlar saf ve testlenebilir.

use chrono::{Datelike, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, Timelike};

use crate::dil::{Dil, katla};
use crate::dm;

/// Süre için üst sınır (10 yıl): taşmayı ve anlamsız değerleri keser.
const AZAMI_SN: i64 = 10 * 366 * 86_400;

pub fn varsayilan_mesaj(dil: Dil) -> &'static str {
    dm!(dil, "Hatırlatma", "Reminder")
}

#[derive(Debug, PartialEq)]
pub struct Ayrisim {
    pub zaman: NaiveDateTime,
    pub mesaj: String,
    /// Zamanın kaydırıldığına dair bilgi notu (ör. "09:00 geçti, yarına kuruldu").
    pub not: Option<String>,
    /// Mesaj yazıldı mı? (Düzenlemede boşsa eski mesaj korunur.)
    pub mesaj_verildi: bool,
}

pub fn ayristir(girdi: &str, simdi: NaiveDateTime, dil: Dil) -> Result<Ayrisim, String> {
    let simdi = simdi.with_nanosecond(0).unwrap_or(simdi);
    let p: Vec<&str> = girdi.split_whitespace().collect();
    if p.is_empty() {
        return Err(dm!(
            dil,
            "zaman gerekli (ör. 10dk, 11:30, yarın 09:00)",
            "a time is required (e.g. 10m, 11:30, tomorrow 09:00)"
        )
        .into());
    }
    let (zaman, tuketilen, not) = zaman_bul(&p, simdi, dil)?;
    let mesaj = p[tuketilen..].join(" ");
    let mesaj_verildi = !mesaj.is_empty();
    let mesaj = if mesaj_verildi {
        mesaj
    } else {
        varsayilan_mesaj(dil).to_string()
    };
    Ok(Ayrisim {
        zaman,
        mesaj,
        not,
        mesaj_verildi,
    })
}

fn zaman_bul(
    p: &[&str],
    simdi: NaiveDateTime,
    dil: Dil,
) -> Result<(NaiveDateTime, usize, Option<String>), String> {
    let ilk = katla(p[0]);

    if let Some(ofset) = gun_kelimesi(&ilk) {
        let saat = p.get(1).and_then(|t| saat_ayristir(t)).ok_or_else(|| {
            dm!(
                dil,
                format!("`{0}` sonrası saat gerekli (ör. {0} 09:00)", p[0]),
                format!("`{0}` must be followed by a time (e.g. {0} 09:00)", p[0])
            )
        })?;
        let z = (simdi.date() + TimeDelta::days(ofset)).and_time(saat);
        if z <= simdi {
            return Err(dm!(
                dil,
                format!("{} {} geçti", p[0], p[1]),
                format!("{} {} has already passed", p[0], p[1])
            ));
        }
        return Ok((z, 2, None));
    }

    if let Some((gun, ay, yil)) = tarih_ayristir(&ilk) {
        let saat = p.get(1).and_then(|t| saat_ayristir(t)).ok_or_else(|| {
            dm!(
                dil,
                format!("tarihten sonra saat gerekli (ör. {} 14:00)", p[0]),
                format!("a date must be followed by a time (e.g. {} 14:00)", p[0])
            )
        })?;
        let gecersiz = || {
            dm!(
                dil,
                format!("`{}` geçersiz tarih", p[0]),
                format!("`{}` is not a valid date", p[0])
            )
        };
        return match yil {
            Some(y) => {
                let z = NaiveDate::from_ymd_opt(y, ay, gun)
                    .ok_or_else(gecersiz)?
                    .and_time(saat);
                if z <= simdi {
                    return Err(dm!(
                        dil,
                        format!("{} {} geçmişte", p[0], p[1]),
                        format!("{} {} is in the past", p[0], p[1])
                    ));
                }
                Ok((z, 2, None))
            }
            None => {
                // Yıl yoksa: bu yıl; geçtiyse (ya da 29.02 yoksa) ilk uygun yıl.
                for y in simdi.year()..simdi.year() + 8 {
                    if let Some(t) = NaiveDate::from_ymd_opt(y, ay, gun) {
                        let z = t.and_time(saat);
                        if z > simdi {
                            let not = (y != simdi.year()).then(|| {
                                dm!(
                                    dil,
                                    format!("bu yılki geçti, {y} için kuruldu"),
                                    format!("already passed this year, set for {y}")
                                )
                            });
                            return Ok((z, 2, not));
                        }
                    }
                }
                Err(gecersiz())
            }
        };
    }

    if let Some(saat) = saat_ayristir(&ilk) {
        let mut z = simdi.date().and_time(saat);
        let mut not = None;
        if z <= simdi {
            z += TimeDelta::days(1);
            not = Some(dm!(
                dil,
                format!("{} geçti, yarına kuruldu", p[0]),
                format!("{} has passed, set for tomorrow", p[0])
            ));
        }
        return Ok((z, 1, not));
    }

    // Süre: ardışık süre parçaları toplanır (`1s 30dk`, `10 dk`).
    let mut toplam: i64 = 0;
    let mut i = 0;
    while i < p.len() {
        let t = katla(p[i]);
        let ilk_parca = i == 0;
        match sure_parcasi(&t, dil) {
            Ok(Sure::Tam(sn)) => {
                toplam = toplam.saturating_add(sn);
                i += 1;
            }
            Ok(Sure::Sayi(n)) => match p.get(i + 1).and_then(|b| birim(&katla(b), dil)) {
                Some(carpan) => {
                    toplam = toplam.saturating_add(n.saturating_mul(carpan));
                    i += 2;
                }
                None if ilk_parca => {
                    return Err(dm!(
                        dil,
                        format!("`{}` için birim gerekli: sn, dk, s, g", p[0]),
                        format!("`{}` needs a unit: s, m, h, d", p[0])
                    ));
                }
                None => break,
            },
            Ok(Sure::Degil) if ilk_parca => {
                return Err(dm!(
                    dil,
                    format!(
                        "`{}` zaman değil (ör. 10dk, 1s30dk, 11:30, yarın 09:00, 28.11 14:00)",
                        p[0]
                    ),
                    format!(
                        "`{}` is not a time (e.g. 10m, 1h30m, 11:30, tomorrow 09:00, 28.11 14:00)",
                        p[0]
                    )
                ));
            }
            Err(e) if ilk_parca => return Err(e),
            _ => break,
        }
        if toplam > AZAMI_SN {
            return Err(dm!(dil, "süre çok uzun", "duration is too long").into());
        }
    }
    if toplam == 0 {
        return Err(dm!(dil, "süre sıfır olamaz", "duration cannot be zero").into());
    }
    Ok((simdi + TimeDelta::seconds(toplam), i, None))
}

enum Sure {
    /// Birimli, saniyeye çevrilmiş.
    Tam(i64),
    /// Çıplak sayı; birim sonraki parçada olabilir.
    Sayi(i64),
    Degil,
}

fn birim(b: &str, dil: Dil) -> Option<i64> {
    Some(match dil {
        Dil::Tr => match b {
            "sn" | "saniye" => 1,
            "dk" | "m" | "dakika" | "min" => 60,
            "s" | "sa" | "h" | "saat" => 3_600,
            "g" | "gun" => 86_400,
            _ => return None,
        },
        Dil::En => match b {
            "s" | "sec" | "secs" | "second" | "seconds" => 1,
            "m" | "min" | "mins" | "minute" | "minutes" => 60,
            "h" | "hr" | "hrs" | "hour" | "hours" => 3_600,
            "d" | "day" | "days" => 86_400,
            _ => return None,
        },
    })
}

fn sure_parcasi(t: &str, dil: Dil) -> Result<Sure, String> {
    if !t.starts_with(|c: char| c.is_ascii_digit()) {
        return Ok(Sure::Degil);
    }
    if t.contains(':') {
        return Err(dm!(
            dil,
            format!("`{t}` geçersiz saat"),
            format!("`{t}` is not a valid time")
        ));
    }
    let buyuk = || dm!(dil, "sayı çok büyük", "number is too large").to_string();
    if t.chars().all(|c| c.is_ascii_digit()) {
        return t.parse().map(Sure::Sayi).map_err(|_| buyuk());
    }
    let mut toplam: i64 = 0;
    let mut kalan = t;
    while !kalan.is_empty() {
        let n_son = kalan
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(kalan.len());
        if n_son == 0 {
            return Err(dm!(
                dil,
                format!("`{t}` anlaşılmadı"),
                format!("`{t}` not understood")
            ));
        }
        let sayi: i64 = kalan[..n_son].parse().map_err(|_| buyuk())?;
        kalan = &kalan[n_son..];
        let b_son = kalan
            .find(|c: char| c.is_ascii_digit())
            .unwrap_or(kalan.len());
        if b_son == 0 {
            return Err(dm!(
                dil,
                format!("`{t}`: son sayının birimi yok"),
                format!("`{t}`: the last number has no unit")
            ));
        }
        let b = &kalan[..b_son];
        let carpan = birim(b, dil).ok_or_else(|| match (dil, b) {
            (Dil::Tr, "d") => format!("`{t}`: `d` belirsiz; dakika için dk, gün için g"),
            (Dil::Tr, _) => format!("`{t}`: `{b}` bilinmeyen birim (sn, dk, s, g)"),
            (Dil::En, _) => format!("`{t}`: unknown unit `{b}` (s, m, h, d)"),
        })?;
        toplam = toplam.saturating_add(sayi.saturating_mul(carpan));
        kalan = &kalan[b_son..];
    }
    Ok(Sure::Tam(toplam))
}

/// Gün kelimeleri her iki dilde de kabul edilir (girdi `katla`nmış gelir).
fn gun_kelimesi(t: &str) -> Option<i64> {
    match t {
        "bugun" | "today" => Some(0),
        "yarin" | "tomorrow" => Some(1),
        _ => None,
    }
}

fn rakam(s: &str, en_az: usize, en_cok: usize) -> Option<u32> {
    (s.len() >= en_az && s.len() <= en_cok && s.chars().all(|c| c.is_ascii_digit()))
        .then(|| s.parse().ok())
        .flatten()
}

/// `HH:MM` ya da `HH:MM:SS`.
fn saat_ayristir(t: &str) -> Option<NaiveTime> {
    let k: Vec<&str> = t.split(':').collect();
    let (h, m, s) = match k.as_slice() {
        [h, m] => (rakam(h, 1, 2)?, rakam(m, 2, 2)?, 0),
        [h, m, s] => (rakam(h, 1, 2)?, rakam(m, 2, 2)?, rakam(s, 2, 2)?),
        _ => return None,
    };
    NaiveTime::from_hms_opt(h, m, s)
}

/// `GG.AA`, `GG.AA.YYYY` (iki haneli yıl 20YY) ya da `YYYY-AA-GG`.
/// Geçerlilik sonra denetlenir.
fn tarih_ayristir(t: &str) -> Option<(u32, u32, Option<i32>)> {
    if let [y, a, g] = t.split('-').collect::<Vec<_>>().as_slice() {
        return Some((
            rakam(g, 1, 2)?,
            rakam(a, 1, 2)?,
            Some(rakam(y, 4, 4)? as i32),
        ));
    }
    let k: Vec<&str> = t.split('.').collect();
    match k.as_slice() {
        [g, a] => Some((rakam(g, 1, 2)?, rakam(a, 1, 2)?, None)),
        [g, a, y] => {
            let yil = match y.len() {
                2 => 2000 + rakam(y, 2, 2)? as i32,
                4 => rakam(y, 4, 4)? as i32,
                _ => return None,
            };
            Some((rakam(g, 1, 2)?, rakam(a, 1, 2)?, Some(yil)))
        }
        _ => None,
    }
}

/// Kalan saniye, yukarı yuvarlanmış (10 dakikalık alarm ilk anda "10dk" görünsün).
pub fn kalan_sn(zaman: NaiveDateTime, simdi: NaiveDateTime) -> i64 {
    let ms = (zaman - simdi).num_milliseconds();
    if ms <= 0 { 0 } else { (ms + 999) / 1000 }
}

/// `1sa 30dk` / `1h 30m`: sıfır olmayan en büyük iki parça.
pub fn kalan_metin(sn: i64, dil: Dil) -> String {
    if sn <= 0 {
        return dm!(dil, "şimdi", "now").into();
    }
    let birimler = dm!(dil, ["g", "sa", "dk", "sn"], ["d", "h", "m", "s"]);
    let degerler = [sn / 86_400, sn % 86_400 / 3_600, sn % 3_600 / 60, sn % 60];
    degerler
        .iter()
        .zip(birimler)
        .filter(|(n, _)| **n > 0)
        .take(2)
        .map(|(n, b)| format!("{n}{b}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// `bugün 14:20:05`, `tomorrow 09:00`, `28.11 14:00`, `03.01.2027 10:00`.
/// Gelecekteki zamanlar için çıktı aynı dilde `ayristir`'a geri verilebilir
/// (düzenleme kutusu bununla doldurulur).
pub fn goster(zaman: NaiveDateTime, simdi: NaiveDateTime, dil: Dil) -> String {
    let saat = if zaman.second() == 0 {
        zaman.format("%H:%M").to_string()
    } else {
        zaman.format("%H:%M:%S").to_string()
    };
    match (zaman.date() - simdi.date()).num_days() {
        0 => format!("{} {saat}", dm!(dil, "bugün", "today")),
        1 => format!("{} {saat}", dm!(dil, "yarın", "tomorrow")),
        _ if zaman.year() == simdi.year() => format!("{} {saat}", zaman.format("%d.%m")),
        _ => format!("{} {saat}", zaman.format("%d.%m.%Y")),
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    const TR: Dil = Dil::Tr;
    const EN: Dil = Dil::En;

    fn an(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M:%S").unwrap()
    }
    fn simdi() -> NaiveDateTime {
        an("2026-11-27 10:45:00")
    }
    fn tamam_d(g: &str, dil: Dil) -> Ayrisim {
        ayristir(g, simdi(), dil).unwrap_or_else(|e| panic!("{g:?}: {e}"))
    }
    fn hata_d(g: &str, dil: Dil) -> String {
        ayristir(g, simdi(), dil).expect_err(g)
    }
    fn tamam(g: &str) -> Ayrisim {
        tamam_d(g, TR)
    }
    fn hata(g: &str) -> String {
        hata_d(g, TR)
    }

    #[test]
    fn sureler() {
        let a = tamam("10dk raporu gönder");
        assert_eq!(a.zaman, an("2026-11-27 10:55:00"));
        assert_eq!(a.mesaj, "raporu gönder");
        assert_eq!(a.not, None);
        assert_eq!(tamam("1s30dk toplantı").zaman, an("2026-11-27 12:15:00"));
        assert_eq!(tamam("45sn çay").zaman, an("2026-11-27 10:45:45"));
        assert_eq!(tamam("2s").zaman, an("2026-11-27 12:45:00"));
        assert_eq!(tamam("2g").zaman, an("2026-11-29 10:45:00"));
        assert_eq!(tamam("5m").zaman, an("2026-11-27 10:50:00"));
        assert_eq!(tamam("1h").zaman, an("2026-11-27 11:45:00"));
        assert_eq!(tamam("10DK").zaman, an("2026-11-27 10:55:00"));
    }

    #[test]
    fn bosluklu_ve_toplanan_sureler() {
        let a = tamam("10 dk çay");
        assert_eq!(a.zaman, an("2026-11-27 10:55:00"));
        assert_eq!(a.mesaj, "çay");
        assert_eq!(tamam("1s 30dk").zaman, an("2026-11-27 12:15:00"));
        assert_eq!(tamam("1 saat 30 dakika x").zaman, an("2026-11-27 12:15:00"));
        // süreden sonra birimsiz sayı mesajın parçasıdır
        assert_eq!(tamam("10dk 5 elma").mesaj, "5 elma");
        assert_eq!(tamam("10dk 3d").mesaj, "3d");
    }

    #[test]
    fn varsayilan_mesaj_dile_gore() {
        assert_eq!(tamam("10dk").mesaj, "Hatırlatma");
        assert_eq!(tamam_d("10m", EN).mesaj, "Reminder");
        assert_eq!(tamam("  10dk   çok   boşluk ").mesaj, "çok boşluk");
    }

    #[test]
    fn saat() {
        let a = tamam("11:30 komutu gir");
        assert_eq!(a.zaman, an("2026-11-27 11:30:00"));
        assert_eq!(a.mesaj, "komutu gir");
        assert_eq!(a.not, None);
        assert_eq!(
            tamam("9:05").zaman,
            an("2026-11-27 09:05:00") + TimeDelta::days(1)
        );
        assert_eq!(tamam("23:59:30").zaman, an("2026-11-27 23:59:30"));
    }

    #[test]
    fn gecmis_saat_yarina_kayar() {
        let a = tamam("09:00 x");
        assert_eq!(a.zaman, an("2026-11-28 09:00:00"));
        assert!(a.not.unwrap().contains("yarına"));
        assert!(tamam_d("09:00 x", EN).not.unwrap().contains("tomorrow"));
        // tam şimdi de geçmiş sayılır
        assert_eq!(tamam("10:45").zaman, an("2026-11-28 10:45:00"));
    }

    #[test]
    fn gun_kelimeleri() {
        let a = tamam("yarın 09:00 yedeği kontrol et");
        assert_eq!(a.zaman, an("2026-11-28 09:00:00"));
        assert_eq!(a.mesaj, "yedeği kontrol et");
        assert_eq!(tamam("YARIN 9:00").zaman, an("2026-11-28 09:00:00"));
        assert_eq!(tamam("yarin 9:00").zaman, an("2026-11-28 09:00:00"));
        assert_eq!(tamam("yari\u{0307}n 9:00").zaman, an("2026-11-28 09:00:00"));
        assert_eq!(tamam("2 GÜN").zaman, an("2026-11-29 10:45:00"));
        assert_eq!(tamam("bugün 18:00").zaman, an("2026-11-27 18:00:00"));
        assert!(hata("bugün 09:00").contains("geçti"));
        assert!(hata("yarın").contains("saat gerekli"));
        assert!(hata("yarın toplantı").contains("saat gerekli"));
    }

    #[test]
    fn tarihler() {
        let a = tamam("28.11 14:00 sunucu bakımı");
        assert_eq!(a.zaman, an("2026-11-28 14:00:00"));
        assert_eq!(a.mesaj, "sunucu bakımı");
        assert_eq!(tamam("28.11.2026 14:00").zaman, an("2026-11-28 14:00:00"));
        assert_eq!(tamam("1.12.26 8:00").zaman, an("2026-12-01 08:00:00"));
        assert_eq!(tamam("2026-12-01 8:00").zaman, an("2026-12-01 08:00:00"));
        let b = tamam("01.01 10:00");
        assert_eq!(b.zaman, an("2027-01-01 10:00:00"));
        assert!(b.not.unwrap().contains("2027"));
        assert_eq!(tamam("29.02 10:00").zaman, an("2028-02-29 10:00:00"));
        assert!(hata("01.01.2026 10:00").contains("geçmişte"));
        assert!(hata("31.02.2027 10:00").contains("geçersiz"));
        assert!(hata("31.02 10:00").contains("geçersiz"));
        assert!(hata("28.11").contains("saat gerekli"));
        assert!(hata("11.30").contains("saat gerekli"));
    }

    #[test]
    fn hatalar() {
        assert!(hata("").contains("zaman gerekli"));
        assert!(hata("   ").contains("zaman gerekli"));
        assert!(hata("10d").contains("belirsiz"));
        assert!(hata("10x çay").contains("bilinmeyen birim"));
        assert!(hata("10 çay").contains("birim gerekli"));
        assert!(hata("10").contains("birim gerekli"));
        assert!(hata("1s30").contains("birimi yok"));
        assert!(hata("toplantı 10dk").contains("zaman değil"));
        assert!(hata("0dk").contains("sıfır"));
        assert!(hata("25:00").contains("geçersiz saat"));
        assert!(hata("99999999999g").contains("uzun"));
        assert!(hata("99999999999999999999dk").contains("büyük"));
    }

    #[test]
    fn ingilizce_soz_dizimi() {
        // `s` İngilizcede saniye, `d` gün
        assert_eq!(tamam_d("45s tea", EN).zaman, an("2026-11-27 10:45:45"));
        assert_eq!(tamam_d("2d", EN).zaman, an("2026-11-29 10:45:00"));
        let a = tamam_d("1h30m stand-up", EN);
        assert_eq!(a.zaman, an("2026-11-27 12:15:00"));
        assert_eq!(a.mesaj, "stand-up");
        assert_eq!(tamam_d("10 min x", EN).zaman, an("2026-11-27 10:55:00"));
        assert_eq!(
            tamam_d("1 hour 30 minutes", EN).zaman,
            an("2026-11-27 12:15:00")
        );
        assert_eq!(
            tamam_d("tomorrow 09:00", EN).zaman,
            an("2026-11-28 09:00:00")
        );
        assert_eq!(tamam_d("today 18:00", EN).zaman, an("2026-11-27 18:00:00"));
        assert_eq!(
            tamam_d("2026-12-01 08:00", EN).zaman,
            an("2026-12-01 08:00:00")
        );
        // gün kelimeleri iki dilde de geçerli
        assert_eq!(tamam_d("yarın 09:00", EN).zaman, an("2026-11-28 09:00:00"));
        assert_eq!(tamam("tomorrow 09:00").zaman, an("2026-11-28 09:00:00"));
        assert!(hata_d("10dk", EN).contains("unknown unit"));
        assert!(hata_d("10", EN).contains("needs a unit"));
        assert!(hata_d("meeting 10m", EN).contains("not a time"));
        assert!(hata_d("today 09:00", EN).contains("already passed"));
    }

    #[test]
    fn mesaj_verildi_mi() {
        assert!(tamam("10dk çay").mesaj_verildi);
        assert!(!tamam("10dk").mesaj_verildi);
    }

    #[test]
    fn gosterim_geri_ayristirilir() {
        for dil in [TR, EN] {
            for z in [
                "2026-11-27 14:20:05",
                "2026-11-27 23:00:00",
                "2026-11-28 09:00:00",
                "2026-11-28 00:00:30",
                "2026-12-03 09:15:00",
                "2027-01-03 09:00:00",
                "2027-12-31 23:59:59",
            ] {
                let z = an(z);
                let metin = format!("{} x", goster(z, simdi(), dil));
                let a = tamam_d(&metin, dil);
                assert_eq!(a.zaman, z, "{metin}");
                assert_eq!(a.not, None, "{metin}");
            }
        }
    }

    #[test]
    fn kalan() {
        assert_eq!(kalan_metin(0, TR), "şimdi");
        assert_eq!(kalan_metin(0, EN), "now");
        assert_eq!(kalan_metin(45, TR), "45sn");
        assert_eq!(kalan_metin(600, TR), "10dk");
        assert_eq!(kalan_metin(552, TR), "9dk 12sn");
        assert_eq!(kalan_metin(5_400, TR), "1sa 30dk");
        assert_eq!(kalan_metin(5_400, EN), "1h 30m");
        assert_eq!(kalan_metin(86_400 + 300, TR), "1g 5dk");
        assert_eq!(kalan_metin(86_400 + 300, EN), "1d 5m");
        let z = an("2026-11-27 10:55:00");
        assert_eq!(kalan_sn(z, simdi()), 600);
        assert_eq!(kalan_sn(z, simdi() + TimeDelta::milliseconds(300)), 600);
        assert_eq!(kalan_sn(z, z + TimeDelta::seconds(5)), 0);
    }

    #[test]
    fn gosterim() {
        let g = |s, d| goster(an(s), simdi(), d);
        assert_eq!(g("2026-11-27 14:20:05", TR), "bugün 14:20:05");
        assert_eq!(g("2026-11-27 14:20:05", EN), "today 14:20:05");
        assert_eq!(g("2026-11-28 09:00:00", TR), "yarın 09:00");
        assert_eq!(g("2026-11-28 09:00:00", EN), "tomorrow 09:00");
        assert_eq!(g("2026-12-03 09:00:00", TR), "03.12 09:00");
        assert_eq!(g("2027-01-03 09:00:00", TR), "03.01.2027 09:00");
    }
}
