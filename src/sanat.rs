//! TUI başlığı: akan gradyanlı TUNU logosu, yarım blok saat, tarih.
//! Renkler bildirim logosuyla aynı aileden (mint → camgöbeği → elektrik mavisi).

use crate::dil::Dil;
use crate::dm;
use chrono::{Datelike, NaiveDateTime, Timelike};
use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
};

const LOGO: [&str; 6] = [
    "████████╗██╗   ██╗███╗   ██╗██╗   ██╗",
    "╚══██╔══╝██║   ██║████╗  ██║██║   ██║",
    "   ██║   ██║   ██║██╔██╗ ██║██║   ██║",
    "   ██║   ██║   ██║██║╚██╗██║██║   ██║",
    "   ██║   ╚██████╔╝██║ ╚████║╚██████╔╝",
    "   ╚═╝    ╚═════╝ ╚═╝  ╚═══╝ ╚═════╝ ",
];
const LOGO_KUCUK: [&str; 2] = ["▀█▀ █ █ █▄ █ █ █", " █  █▄█ █ ▀█ █▄█"];

type Rgb = (u8, u8, u8);
pub const VURGU: Rgb = (60, 230, 200);
const MINT: Rgb = (80, 250, 160);
const CAMGOBEGI: Rgb = (0, 200, 235);
const MAVI: Rgb = (110, 115, 255);
pub const ACIK: Rgb = (230, 245, 255);

pub fn rgb(c: Rgb) -> Color {
    Color::Rgb(c.0, c.1, c.2)
}

fn karistir(a: Rgb, b: Rgb, f: f32) -> Rgb {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * f).round() as u8;
    (l(a.0, b.0), l(a.1, b.1), l(a.2, b.2))
}

/// t ∈ [0,1] → mint → camgöbeği → elektrik mavisi.
fn gradyan(t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    if t < 0.5 {
        karistir(MINT, CAMGOBEGI, t * 2.0)
    } else {
        karistir(CAMGOBEGI, MAVI, (t - 0.5) * 2.0)
    }
}

fn karart(c: Rgb, f: f32) -> Rgb {
    karistir((0, 0, 0), c, f)
}

/// Sütun konumu ve zamana göre soldan sağa akan dalga (bir tur ≈ 7 sn).
fn dalga(x: usize, genislik: usize, faz: f32) -> f32 {
    let u = x as f32 / genislik.max(1) as f32;
    0.5 + 0.5 * (std::f32::consts::TAU * (u * 0.9 - faz / 7.0)).sin()
}

// ───────────── Büyük logo: yarım blok piksel, 3B ekstrüzyon, parlama ─────────────

/// Harf ölçüleri (piksel). Bir terminal satırı = 2 piksel (`▀` ön/arka plan).
const HARF_W: usize = 11;
const HARF_H: usize = 14;
const HARF_ARA: usize = 3;
/// Sağ-alt yöne ekstrüzyon derinliği (piksel).
const DERINLIK: usize = 3;
const HARFLER: [char; 4] = ['T', 'U', 'N', 'U'];
const MOR: Rgb = (175, 105, 255);

const fn yazi_w() -> usize {
    HARFLER.len() * HARF_W + (HARFLER.len() - 1) * HARF_ARA
}

fn harf_piksel(h: char, x: usize, y: usize) -> bool {
    let (w, son) = (HARF_W, HARF_H - 1);
    match h {
        'T' => {
            if y < 3 {
                !(y == 0 && (x == 0 || x == w - 1))
            } else {
                (4..=6).contains(&x)
            }
        }
        'U' => match y {
            _ if y == son - 2 => x < 4 || x >= w - 4,
            _ if y == son - 1 => x >= 1 && x < w - 1,
            _ if y == son => x >= 2 && x < w - 2,
            _ => x < 3 || x >= w - 3,
        },
        'N' => {
            let d = 0.6 + y as f32 * (w as f32 - 4.2) / son as f32;
            x < 3 || x >= w - 3 || (d <= x as f32 && (x as f32) < d + 3.2)
        }
        _ => false,
    }
}

fn yazi_piksel(x: isize, y: isize) -> bool {
    if x < 0 || y < 0 || y as usize >= HARF_H {
        return false;
    }
    let (x, y) = (x as usize, y as usize);
    let adim = HARF_W + HARF_ARA;
    let (i, hx) = (x / adim, x % adim);
    i < HARFLER.len() && hx < HARF_W && harf_piksel(HARFLER[i], hx, y)
}

/// mint → camgöbeği → mavi → mor.
fn gradyan4(t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0) * 3.0;
    let duraklar = [MINT, CAMGOBEGI, MAVI, MOR];
    let i = (t as usize).min(2);
    karistir(duraklar[i], duraklar[i + 1], t - i as f32)
}

fn piksel_rengi(x: isize, y: isize, faz: f32) -> Option<Rgb> {
    let (w, h) = (yazi_w() as f32, HARF_H as f32);
    // Çapraz, zamanla akan gradyan.
    let renk = |x: isize, y: isize| {
        let u = (x as f32 + y as f32 * 1.8) / (w + h * 1.8);
        gradyan4(0.5 + 0.5 * (std::f32::consts::TAU * (u * 0.8 - faz / 9.0)).sin())
    };
    if yazi_piksel(x, y) {
        let mut c = renk(x, y);
        // Üstten hafif parlaklık: cam/metal hissi.
        c = karistir(c, (255, 255, 255), 0.28 * (1.0 - y as f32 / h).powi(2));
        // Parlama bandı: 6 sn'de bir soldan sağa çapraz geçer.
        let tur = 6.0;
        let konum = (faz % tur) / tur * (w + 50.0) - 25.0;
        let uzaklik = (x as f32 - y as f32 * 0.6 - konum).abs();
        if uzaklik < 3.0 {
            c = karistir(c, (255, 255, 255), 0.75 * (1.0 - uzaklik / 3.0));
        }
        return Some(c);
    }
    // Ekstrüzyon: sol-üstte harf varsa derinlik tonu (uzaklaştıkça koyu).
    (1..=DERINLIK as isize)
        .find(|&k| yazi_piksel(x - k, y - k))
        .map(|k| karart(renk(x - k, y - k), 0.42 - 0.08 * k as f32))
}

pub fn buyuk_logo_boyutu() -> (u16, u16) {
    let w = yazi_w() + DERINLIK;
    let h = HARF_H + DERINLIK;
    (w as u16, h.div_ceil(2) as u16)
}

/// İki piksel satırı tek terminal satırına: üst = ön plan `▀`, alt = arka plan.
pub fn buyuk_logo(faz: f32) -> Vec<Line<'static>> {
    let (w, satir) = buyuk_logo_boyutu();
    (0..satir as isize)
        .map(|r| {
            let spans: Vec<Span> = (0..w as isize)
                .map(|x| yarim_blok(piksel_rengi(x, 2 * r, faz), piksel_rengi(x, 2 * r + 1, faz)))
                .collect();
            Line::from(spans)
        })
        .collect()
}

// ───────────── Penguen: yarım blok piksel art (bildirim logosunun TUI hâli) ─────────────

/// Kanadına "unutma" ipi bağlamış, ne için bağladığını hatırlamaya çalışan
/// penguen. Harfler renk kodudur (bkz. `penguen_rengi`), `.` boş.
const PENGUEN: [&str; 18] = [
    "..QQQ.....................",
    ".QqqqQ....................",
    ".Q..qQ......DGGGGD........",
    "....Qq.....GGGGGGGG.....GG",
    "...Qq.....GEBBGEBBG....GGD",
    "...Qq.....GEBBGEBBG...TGGD",
    "..........GBBYYYBBG..TTTD.",
    "...Q......GGBBYYBBGG.GTGT.",
    "...q.....DGGBBBBBGGGGG....",
    "........DGGBBBBBBBGGGD....",
    ".......DGGBBBBBBBBBGD.....",
    "......DGGBBBBBBBBBBGG.....",
    "......DGBBBBBBBBBBBBG.....",
    ".......GBBBBBBBBBBBBG.....",
    ".......DGBBBBBBBBBBGD.....",
    "........DGGBBBBBBGGD......",
    ".......YYYYDGGGGDYYYY.....",
    ".......OOOO......OOOO.....",
];
/// Soru işaretinin bulunduğu sütunlar (zıplama animasyonu yalnız bunlara uygulanır).
const SORU_SUTUN: usize = 6;

fn penguen_rengi(c: char) -> Option<Rgb> {
    Some(match c {
        'G' => (74, 86, 118),
        'D' => (48, 56, 80),
        'B' => (236, 242, 250),
        'E' => (16, 20, 30),
        'Y' => (246, 185, 59),
        'O' => (214, 150, 30),
        'T' => (46, 196, 182),
        'Q' => (110, 180, 255),
        'q' => (58, 109, 255),
        _ => return None,
    })
}

pub fn penguen_boyutu() -> (u16, u16) {
    (PENGUEN[0].len() as u16, PENGUEN.len().div_ceil(2) as u16)
}

/// Göz akı bölgeleri: (ilk sütun, genişlik); göz bebeği satırları.
const GOZLER: [(usize, usize); 2] = [(11, 3), (15, 3)];
const GOZ_SATIRLARI: [usize; 2] = [4, 5];
/// Göz bebeğinin göz akı içindeki konumu, 0,7 sn'lik adımlarla:
/// sola (soru işaretine) bakıp bekler, ortadan sağa gidip döner.
const BAKIS: [usize; 8] = [0, 0, 0, 1, 2, 2, 1, 0];

/// Penguen; soru işareti saniyede bir piksel yukarı-aşağı zıplar, gözler
/// sağa sola bakar.
pub fn penguen(faz: f32) -> Vec<Line<'static>> {
    let zipla = (faz as usize) % 2;
    let bakis = BAKIS[(faz / 0.7) as usize % BAKIS.len()];
    let piksel = |x: usize, y: usize| -> Option<Rgb> {
        if GOZ_SATIRLARI.contains(&y)
            && let Some(&(bas, _)) = GOZLER.iter().find(|(b, g)| (*b..b + g).contains(&x))
        {
            return penguen_rengi(if x == bas + bakis { 'E' } else { 'B' });
        }
        let kaynak_y = if x < SORU_SUTUN {
            (y + zipla).checked_sub(1)?
        } else {
            y
        };
        let c = PENGUEN.get(kaynak_y)?.as_bytes().get(x).copied()? as char;
        penguen_rengi(c)
    };
    let (w, satir) = penguen_boyutu();
    (0..satir as usize)
        .map(|r| {
            let spans: Vec<Span> = (0..w as usize)
                .map(|x| yarim_blok(piksel(x, 2 * r), piksel(x, 2 * r + 1)))
                .collect();
            Line::from(spans)
        })
        .collect()
}

/// İki pikseli tek hücreye çizer: üst = ön plan `▀`, alt = arka plan.
fn yarim_blok(ust: Option<Rgb>, alt: Option<Rgb>) -> Span<'static> {
    match (ust, alt) {
        (Some(u), Some(a)) => Span::styled("▀", Style::new().fg(rgb(u)).bg(rgb(a))),
        (Some(u), None) => Span::styled("▀", Style::new().fg(rgb(u))),
        (None, Some(a)) => Span::styled("▄", Style::new().fg(rgb(a))),
        (None, None) => Span::raw(" "),
    }
}

pub fn logo_boyutu(kucuk: bool) -> (u16, u16) {
    let s: &[&str] = if kucuk { &LOGO_KUCUK } else { &LOGO };
    let w = s.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    (w as u16, s.len() as u16)
}

/// Dolu bloklar parlak gradyan, kutu çizgisi gölgeler aynı rengin koyusu.
pub fn logo(faz: f32, kucuk: bool) -> Vec<Line<'static>> {
    let satirlar: &[&str] = if kucuk { &LOGO_KUCUK } else { &LOGO };
    let w = logo_boyutu(kucuk).0 as usize;
    satirlar
        .iter()
        .map(|s| {
            let spans: Vec<Span> = s
                .chars()
                .enumerate()
                .map(|(x, c)| {
                    let renk = gradyan(dalga(x, w, faz));
                    let stil = match c {
                        ' ' => Style::new(),
                        '█' | '▀' | '▄' => {
                            Style::new().fg(rgb(renk)).add_modifier(Modifier::BOLD)
                        }
                        _ => Style::new().fg(rgb(karart(renk, 0.45))),
                    };
                    Span::styled(c.to_string(), stil)
                })
                .collect();
            Line::from(spans)
        })
        .collect()
}

/// 3 satır × 3 sütun yarım blok rakamlar (6 piksel yüksekliğinde).
fn rakam(c: char) -> [&'static str; 3] {
    match c {
        '0' => ["█▀█", "█ █", "▀▀▀"],
        '1' => ["▀█ ", " █ ", "▀▀▀"],
        '2' => ["▀▀█", "█▀▀", "▀▀▀"],
        '3' => ["▀▀█", " ▀█", "▀▀▀"],
        '4' => ["█ █", "▀▀█", "  ▀"],
        '5' => ["█▀▀", "▀▀█", "▀▀▀"],
        '6' => ["█▀▀", "█▀█", "▀▀▀"],
        '7' => ["▀▀█", "  █", "  ▀"],
        '8' => ["█▀█", "█▀█", "▀▀▀"],
        '9' => ["█▀█", "▀▀█", "▀▀▀"],
        ':' => ["▄", "▄", " "],
        '.' => [" ", " ", "▀"],
        _ => ["   ", "   ", "   "],
    }
}

/// `HH:MM:SS` metninin sütun genişliği (rakamlar arası bir boşlukla).
pub fn saat_genisligi() -> u16 {
    buyuk_satirlar("00:00:00")[0].chars().count() as u16
}

fn buyuk_satirlar(metin: &str) -> [String; 3] {
    let mut r = [String::new(), String::new(), String::new()];
    for (i, c) in metin.chars().enumerate() {
        for (j, satir) in r.iter_mut().enumerate() {
            if i > 0 {
                satir.push(' ');
            }
            satir.push_str(rakam(c)[j]);
        }
    }
    r
}

/// Parçaları (metin, stil) büyük rakamlarla, aralarında bir boşlukla yazar.
fn buyuk_yazi(parcalar: &[(&str, Style)]) -> Vec<Line<'static>> {
    let cizimler: Vec<_> = parcalar.iter().map(|(m, _)| buyuk_satirlar(m)).collect();
    (0..3)
        .map(|j| {
            let mut spans = Vec::new();
            for (k, ((_, stil), c)) in parcalar.iter().zip(&cizimler).enumerate() {
                if k > 0 {
                    spans.push(Span::raw(" "));
                }
                spans.push(Span::styled(c[j].clone(), *stil));
            }
            Line::from(spans)
        })
        .collect()
}

fn buyuk_stiller(simdi: NaiveDateTime) -> (Style, Style, Style) {
    let ana = Style::new().fg(rgb(ACIK)).add_modifier(Modifier::BOLD);
    let ikincil = Style::new().fg(rgb(VURGU));
    let ayrac = if simdi.second().is_multiple_of(2) {
        Style::new().fg(rgb(VURGU))
    } else {
        Style::new().fg(rgb(karart(VURGU, 0.35)))
    };
    (ana, ayrac, ikincil)
}

/// Canlı saat `HH:MM:SS`: saat-dakika açık, saniye vurgu rengi, iki nokta her
/// saniye yanıp söner.
pub fn saat(simdi: NaiveDateTime) -> Vec<Line<'static>> {
    let (ana, ayrac, ikincil) = buyuk_stiller(simdi);
    let (hm, sn) = (
        simdi.format("%H:%M").to_string(),
        simdi.format("%S").to_string(),
    );
    buyuk_yazi(&[(&hm, ana), (":", ayrac), (&sn, ikincil)])
}

const GUNLER_TR: [&str; 7] = [
    "Pazartesi",
    "Salı",
    "Çarşamba",
    "Perşembe",
    "Cuma",
    "Cumartesi",
    "Pazar",
];
const GUNLER_EN: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

const AYLAR_TR: [&str; 12] = [
    "Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim",
    "Kasım", "Aralık",
];
const AYLAR_EN: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// Saatin altındaki yazıyla tarih: `27 Kasım 2026, Cuma` / `Friday, 27 November 2026`.
pub fn tarih_metni(simdi: NaiveDateTime, dil: Dil) -> String {
    let gun = dm!(dil, GUNLER_TR, GUNLER_EN)[simdi.weekday().num_days_from_monday() as usize];
    let ay = dm!(dil, AYLAR_TR, AYLAR_EN)[simdi.month0() as usize];
    dm!(
        dil,
        format!("{} {ay} {}, {gun}", simdi.day(), simdi.year()),
        format!("{gun}, {} {ay} {}", simdi.day(), simdi.year())
    )
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn logo_satirlari_esit_genislikte() {
        for s in [&LOGO[..], &LOGO_KUCUK[..]] {
            let w = s[0].chars().count();
            assert!(s.iter().all(|l| l.chars().count() == w));
        }
    }

    #[test]
    fn rakamlar_esit_genislikte() {
        for c in "0123456789".chars() {
            assert!(rakam(c).iter().all(|s| s.chars().count() == 3), "{c}");
        }
        let s = buyuk_satirlar("12:34:56");
        assert!(
            s.iter()
                .all(|l| l.chars().count() == saat_genisligi() as usize)
        );
    }

    #[test]
    fn buyuk_logo_olculeri() {
        let (w, h) = buyuk_logo_boyutu();
        for faz in [0.0, 2.5, 5.9] {
            let l = buyuk_logo(faz);
            assert_eq!(l.len(), h as usize);
            assert!(l.iter().all(|s| s.width() == w as usize));
        }
        // Her harfin en az bir pikseli dolu, harf aralarında piksel yok.
        for i in 0..HARFLER.len() {
            let x0 = (i * (HARF_W + HARF_ARA)) as isize;
            assert!((0..HARF_H as isize).any(|y| yazi_piksel(x0, y)));
            if i + 1 < HARFLER.len() {
                let ara = x0 + HARF_W as isize;
                assert!((0..HARF_H as isize).all(|y| !yazi_piksel(ara, y)));
            }
        }
    }

    #[test]
    fn tarih_metni_iki_dilde() {
        let z = NaiveDateTime::parse_from_str("2026-11-27 10:00:00", "%Y-%m-%d %H:%M:%S").unwrap();
        assert_eq!(tarih_metni(z, Dil::Tr), "27 Kasım 2026, Cuma");
        assert_eq!(tarih_metni(z, Dil::En), "Friday, 27 November 2026");
    }

    #[test]
    fn penguen_olculeri() {
        let w = PENGUEN[0].len();
        assert!(PENGUEN.iter().all(|r| r.len() == w));
        assert!(
            PENGUEN
                .iter()
                .all(|r| r.chars().all(|c| c == '.' || penguen_rengi(c).is_some()))
        );
        // soru işareti sütunlarında yalnız soru işareti var (zıplama yalnız ona uygulanır)
        assert!(PENGUEN.iter().all(|r| {
            r[..SORU_SUTUN]
                .chars()
                .all(|c| matches!(c, '.' | 'Q' | 'q'))
        }));
        // göz bölgeleri haritada göz akı/bebeği; her bakışta her gözde tek bebek
        for &y in &GOZ_SATIRLARI {
            for &(b, g) in &GOZLER {
                assert!(PENGUEN[y][b..b + g].chars().all(|c| matches!(c, 'B' | 'E')));
            }
        }
        assert!(BAKIS.iter().all(|&b| GOZLER.iter().all(|&(_, g)| b < g)));
        let (pw, ph) = penguen_boyutu();
        for faz in [0.0, 1.0, 2.2, 3.5] {
            let l = penguen(faz);
            assert_eq!(l.len(), ph as usize);
            assert!(l.iter().all(|s| s.width() == pw as usize));
        }
    }
}
