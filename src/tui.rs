//! Canlı geri sayımlı liste, yeni/düzenle kutusu, silme onayı.
//!
//! Kısayollar dile göre tek tablodan gelir (`liste_kisayollari`); tuş işleme
//! ve alt satırdaki ipuçları aynı tabloyu kullanır, böylece tuş ile etiket her
//! dilde birbirine uyar (Türkçede `y` yeni, İngilizcede `n` new).

use std::time::{Duration, Instant};

use chrono::{Local, NaiveDateTime};
use ratatui::{
    DefaultTerminal, Frame,
    crossterm::{
        event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
        execute,
        terminal::{BeginSynchronizedUpdate, EndSynchronizedUpdate},
    },
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Clear, HighlightSpacing, Paragraph, Row, Table, TableState},
};

use crate::dil::{self, Dil, dil, t};
use crate::dm;
use crate::girdi::Girdi;
use crate::sanat::{self, ACIK, VURGU, rgb};
use crate::{alarm, zaman};

const CIZGI: Color = Color::Rgb(75, 90, 100);
const TUS_ZEMIN: Color = Color::Rgb(20, 60, 62);
const SECILI_ZEMIN: Color = Color::Rgb(22, 48, 54);

enum Kip {
    Liste,
    Yeni(Girdi),
    Duzenle(u32, Girdi),
    SilOnay(alarm::Alarm),
}

#[derive(Clone, Copy, PartialEq)]
enum LogoTuru {
    Buyuk,
    Orta,
    Kucuk,
}

#[derive(Clone, Copy, PartialEq)]
enum Eylem {
    Yeni,
    Duzenle,
    Sil,
    Cik,
}

/// Liste kipinin harf kısayolları: (tuş, eylem, etiket).
fn liste_kisayollari(d: Dil) -> [(char, Eylem, &'static str); 4] {
    dm!(
        d,
        [
            ('y', Eylem::Yeni, "yeni"),
            ('d', Eylem::Duzenle, "düzenle"),
            ('s', Eylem::Sil, "sil"),
            ('ç', Eylem::Cik, "çık"),
        ],
        [
            ('n', Eylem::Yeni, "new"),
            ('e', Eylem::Duzenle, "edit"),
            ('d', Eylem::Sil, "delete"),
            ('q', Eylem::Cik, "quit"),
        ]
    )
}

/// Silme onayı: (evet tuşu, etiket, hayır tuşu, etiket).
fn onay_tuslari(d: Dil) -> (char, &'static str, char, &'static str) {
    dm!(d, ('e', "evet", 'h', "hayır"), ('y', "yes", 'n', "no"))
}

struct Uygulama {
    alarmlar: Vec<alarm::Alarm>,
    secim: TableState,
    kip: Kip,
    /// (metin, hata mı)
    durum: Option<(String, bool)>,
    son_yenileme: Instant,
    baslangic: Instant,
    cik: bool,
}

pub fn calistir() -> Result<(), String> {
    let mut terminal = ratatui::init();
    let sonuc = Uygulama::yeni().dongu(&mut terminal);
    ratatui::restore();
    sonuc
}

impl Uygulama {
    fn yeni() -> Self {
        let mut u = Uygulama {
            alarmlar: Vec::new(),
            secim: TableState::default(),
            kip: Kip::Liste,
            durum: None,
            son_yenileme: Instant::now(),
            baslangic: Instant::now(),
            cik: false,
        };
        u.yenile(None);
        u
    }

    /// Diskten yeniden okur; seçimi id'ye göre korur.
    fn yenile(&mut self, sec: Option<u32>) {
        let onceki = sec.or_else(|| self.secili().map(|a| a.id));
        let eski_indis = self.secim.selected().unwrap_or(0);
        self.alarmlar = alarm::liste();
        self.son_yenileme = Instant::now();
        let indis = onceki
            .and_then(|id| self.alarmlar.iter().position(|a| a.id == id))
            .unwrap_or(eski_indis.min(self.alarmlar.len().saturating_sub(1)));
        self.secim
            .select((!self.alarmlar.is_empty()).then_some(indis));
    }

    fn secili(&self) -> Option<&alarm::Alarm> {
        self.secim.selected().and_then(|i| self.alarmlar.get(i))
    }

    fn dongu(&mut self, terminal: &mut DefaultTerminal) -> Result<(), String> {
        while !self.cik {
            // Her kare senkronize güncelleme içinde basılır (yırtılma olmaz).
            let _ = execute!(std::io::stdout(), BeginSynchronizedUpdate);
            let cizim = terminal.draw(|f| self.ciz(f)).map(|_| ());
            let _ = execute!(std::io::stdout(), EndSynchronizedUpdate);
            cizim.map_err(|e| e.to_string())?;
            if event::poll(Duration::from_millis(100)).map_err(|e| e.to_string())?
                && let Event::Key(k) = event::read().map_err(|e| e.to_string())?
                && k.kind == KeyEventKind::Press
            {
                self.tus(k);
            }
            if self.son_yenileme.elapsed() >= Duration::from_secs(1) {
                self.yenile(None);
            }
        }
        Ok(())
    }

    fn eylem(&mut self, e: Eylem) {
        match e {
            Eylem::Cik => self.cik = true,
            Eylem::Yeni => {
                self.durum = None;
                self.kip = Kip::Yeni(Girdi::default());
            }
            Eylem::Duzenle => {
                if let Some(a) = self.secili() {
                    let simdi = Local::now().naive_local();
                    let metin = format!("{} {}", zaman::goster(a.zaman, simdi, dil()), a.mesaj);
                    self.kip = Kip::Duzenle(a.id, Girdi::yeni(&metin));
                    self.durum = None;
                }
            }
            Eylem::Sil => {
                if let Some(a) = self.secili().cloned() {
                    self.durum = None;
                    self.kip = Kip::SilOnay(a);
                }
            }
        }
    }

    fn tus(&mut self, k: KeyEvent) {
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        if ctrl && k.code == KeyCode::Char('c') {
            self.cik = true;
            return;
        }
        let d = dil();
        let harf = match k.code {
            KeyCode::Char(c) => c.to_lowercase().next(),
            _ => None,
        };
        match &mut self.kip {
            Kip::Liste => {
                if let Some(c) = harf
                    && let Some((_, e, _)) = liste_kisayollari(d).iter().find(|(t, ..)| *t == c)
                {
                    self.eylem(*e);
                } else {
                    match (k.code, harf) {
                        (KeyCode::Enter, _) => self.eylem(Eylem::Duzenle),
                        (KeyCode::Delete, _) => self.eylem(Eylem::Sil),
                        (KeyCode::Esc, _) | (_, Some('q')) => self.eylem(Eylem::Cik),
                        (KeyCode::Down, _) | (_, Some('j')) => self.secim.select_next(),
                        (KeyCode::Up, _) | (_, Some('k')) => self.secim.select_previous(),
                        (KeyCode::Home, _) => self.secim.select_first(),
                        (KeyCode::End, _) => self.secim.select_last(),
                        (_, Some('l')) => self.dil_degistir(),
                        _ => {}
                    }
                }
            }
            Kip::SilOnay(a) => {
                let (evet, _, hayir, _) = onay_tuslari(d);
                if k.code == KeyCode::Enter || harf == Some(evet) {
                    let a = a.clone();
                    self.kip = Kip::Liste;
                    self.sil(&a);
                } else if k.code == KeyCode::Esc || harf == Some(hayir) {
                    self.kip = Kip::Liste;
                }
            }
            Kip::Yeni(g) | Kip::Duzenle(_, g) => match k.code {
                KeyCode::Esc => {
                    self.durum = None;
                    self.kip = Kip::Liste;
                }
                KeyCode::Enter => self.onayla(),
                KeyCode::Backspace if ctrl => g.kelime_sil(),
                KeyCode::Backspace => g.geri_sil(),
                KeyCode::Delete => g.ileri_sil(),
                KeyCode::Left if ctrl => g.kelime_sol(),
                KeyCode::Right if ctrl => g.kelime_sag(),
                KeyCode::Left => g.sol(),
                KeyCode::Right => g.sag(),
                KeyCode::Home => g.basa(),
                KeyCode::End => g.sona(),
                KeyCode::Char('a') if ctrl => g.basa(),
                KeyCode::Char('e') if ctrl => g.sona(),
                KeyCode::Char('u') if ctrl => g.basa_kadar_sil(),
                KeyCode::Char('w' | 'h') if ctrl => g.kelime_sil(),
                KeyCode::Char(c) if !ctrl => g.yaz(c),
                _ => {}
            },
        }
        // select_next son öğeyi aşabiliyor; sınırla.
        if let Some(i) = self.secim.selected()
            && i >= self.alarmlar.len()
        {
            self.secim.select(self.alarmlar.len().checked_sub(1));
        }
    }

    fn dil_degistir(&mut self) {
        let yeni = dil().diger();
        self.durum = Some(match dil::kaydet(yeni) {
            Ok(()) => (
                dm!(yeni, "Arayüz dili: Türkçe", "Interface language: English").to_string(),
                false,
            ),
            Err(e) => (e, true),
        });
    }

    /// Yeni/düzenle kutusunda Enter.
    fn onayla(&mut self) {
        let simdi = Local::now().naive_local();
        let d = dil();
        let sonuc = match &self.kip {
            Kip::Yeni(g) => zaman::ayristir(g.metin(), simdi, d).and_then(|a| {
                alarm::ekle(a.zaman, &a.mesaj).map(|k| (k, a.not, t("kuruldu", "set")))
            }),
            Kip::Duzenle(id, g) => alarm::duzenle(*id, g.metin(), simdi)
                .map(|(k, not)| (k, not, t("güncellendi", "updated"))),
            _ => return,
        };
        match sonuc {
            Ok((k, not, ne)) => {
                let mut m = format!("#{} {ne} · {}", k.id, zaman::goster(k.zaman, simdi, d));
                if let Some(n) = not {
                    m.push_str(&format!(" ({n})"));
                }
                self.durum = Some((m, false));
                self.kip = Kip::Liste;
                self.yenile(Some(k.id));
            }
            Err(e) => self.durum = Some((e, true)),
        }
    }

    fn sil(&mut self, a: &alarm::Alarm) {
        self.durum = Some(match alarm::sil(a.id) {
            Ok(()) => (
                format!("#{} {} · {}", a.id, t("silindi", "deleted"), a.mesaj),
                false,
            ),
            Err(e) => (e, true),
        });
        self.yenile(None);
    }

    fn ciz(&mut self, f: &mut Frame) {
        let simdi = Local::now().naive_local();
        let alan = f.area();
        let kutu_var = matches!(self.kip, Kip::Yeni(_) | Kip::Duzenle(..));

        // Başlık pencereye göre: büyük piksel logo, ANSI logo, küçük logo ya da hiç.
        let (buyuk_w, buyuk_h) = sanat::buyuk_logo_boyutu();
        let (orta_w, orta_h) = sanat::logo_boyutu(false);
        let tur = if alan.height >= buyuk_h + 20 && alan.width >= buyuk_w + 4 {
            Some(LogoTuru::Buyuk)
        } else if alan.height >= orta_h + 15 && alan.width >= orta_w + 4 {
            Some(LogoTuru::Orta)
        } else if alan.height >= 12 {
            Some(LogoTuru::Kucuk)
        } else {
            None
        };
        // boş satır + logo (+ boşluk + alt yazı) + alt boşluk
        let baslik_h = match tur {
            Some(LogoTuru::Buyuk) => buyuk_h + 4,
            Some(LogoTuru::Orta) => orta_h + 4,
            Some(LogoTuru::Kucuk) => 3,
            None => 0,
        };
        let [baslik, liste, kutu, durum, yardim] = Layout::vertical([
            Constraint::Length(baslik_h),
            Constraint::Min(3),
            Constraint::Length(if kutu_var { 3 } else { 0 }),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(alan);

        if let Some(tur) = tur {
            self.ciz_baslik(f, baslik, simdi, tur);
        }
        self.ciz_liste(f, liste, simdi);
        if kutu_var {
            self.ciz_girdi(f, kutu);
        }
        f.render_widget(Paragraph::new(self.durum_satiri(simdi)), durum);
        f.render_widget(Paragraph::new(self.ipuclari()), yardim);
        if let Kip::SilOnay(a) = &self.kip {
            self.ciz_sil_onay(f, a, simdi);
        }
    }

    fn ciz_girdi(&self, f: &mut Frame, kutu: Rect) {
        let (Kip::Yeni(g) | Kip::Duzenle(_, g)) = &self.kip else {
            return;
        };
        let baslik = match &self.kip {
            Kip::Duzenle(id, _) => dm!(dil(), format!(" #{id} düzenle "), format!(" edit #{id} ")),
            _ => t(" yeni alarm ", " new alarm ").to_string(),
        };
        let (once, imlecteki, sonra) = g.parcalar();
        let istem = Span::styled("❯ ", Style::new().fg(rgb(VURGU)).bold());
        let imlec_x = Line::from(vec![istem.clone(), Span::raw(once)]).width() as u16;
        let satir = Line::from(vec![
            istem,
            Span::raw(once),
            Span::raw(imlecteki.map(String::from).unwrap_or_default()),
            Span::raw(sonra),
        ]);
        let blok = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::new().fg(rgb(VURGU)))
            .title(Line::from(baslik).fg(rgb(VURGU)).bold());
        f.render_widget(Paragraph::new(satir).block(blok), kutu);
        // Terminal imleci gizli tutulur, yerine sabit blok çizilir:
        // animasyonlu yeniden çizimde gerçek imleç hücreler arasında
        // gezdiği için titrer.
        let imlec = (
            (kutu.x + 1 + imlec_x).min(kutu.right().saturating_sub(2)),
            kutu.y + 1,
        );
        f.buffer_mut()[imlec].set_style(Style::new().fg(Color::Black).bg(rgb(VURGU)));
    }

    fn durum_satiri(&self, simdi: NaiveDateTime) -> Line<'static> {
        match (&self.kip, &self.durum) {
            (_, Some((m, true))) => Line::from(format!(" ✗ {m}")).fg(Color::LightRed),
            (Kip::Yeni(g), _) if g.metin().trim().is_empty() => Line::from(t(
                " ör: 10dk çay · 1s30dk toplantı · 11:30 x · yarın 09:00 x · 28.11 14:00 x",
                " e.g. 10m tea · 1h30m meeting · 11:30 x · tomorrow 09:00 x · 28.11 14:00 x",
            ))
            .dim(),
            (Kip::Yeni(g), _) => onizleme(g.metin(), None, simdi),
            (Kip::Duzenle(id, g), _) => {
                onizleme(g.metin(), self.alarmlar.iter().find(|a| a.id == *id), simdi)
            }
            (_, Some((m, false))) => Line::from(format!(" ✓ {m}")).fg(Color::LightGreen),
            (_, None) => Line::default(),
        }
    }

    /// Alt satırdaki kısayol ipuçları; liste kipinde `liste_kisayollari`'ndan.
    fn ipuclari(&self) -> Line<'static> {
        let d = dil();
        let mut ciftler: Vec<(String, &str)> = match self.kip {
            Kip::Yeni(_) | Kip::Duzenle(..) => vec![
                ("Enter".into(), t("kaydet", "save")),
                ("Esc".into(), t("vazgeç", "cancel")),
                ("←→".into(), t("imleç", "cursor")),
                ("^W".into(), t("kelime sil", "delete word")),
                ("^U".into(), t("başa kadar sil", "delete to start")),
            ],
            Kip::SilOnay(_) => {
                let (e, ee, h, he) = onay_tuslari(d);
                vec![(e.to_string(), ee), (h.to_string(), he)]
            }
            Kip::Liste => {
                let mut v: Vec<(String, &str)> = liste_kisayollari(d)
                    .iter()
                    .filter(|(_, e, _)| *e != Eylem::Cik)
                    .map(|(c, _, etiket)| (c.to_string(), *etiket))
                    .collect();
                v.push(("↑↓".into(), t("gez", "move")));
                v.push(("L".into(), t("English", "Türkçe")));
                let (c, _, etiket) = liste_kisayollari(d)[3];
                v.push((c.to_string(), etiket));
                v
            }
        };
        let mut s = vec![Span::raw(" ")];
        for (tus, ne) in ciftler.drain(..) {
            s.push(tus_kapagi(tus));
            s.push(Span::styled(
                format!(" {ne}  "),
                Style::new().fg(Color::Gray),
            ));
        }
        Line::from(s)
    }

    /// Ortada silme onayı penceresi.
    fn ciz_sil_onay(&self, f: &mut Frame, a: &alarm::Alarm, simdi: NaiveDateTime) {
        let d = dil();
        let mesaj: String = a.mesaj.chars().take(40).collect();
        let bilgi = format!(
            "#{} · {} · {}",
            a.id,
            zaman::goster(a.zaman, simdi, d),
            mesaj
        );
        let alan = f.area();
        let w = (bilgi.chars().count() as u16 + 6).clamp(36, alan.width);
        let h = 7;
        let kutu = Rect {
            x: alan.x + alan.width.saturating_sub(w) / 2,
            y: alan.y + alan.height.saturating_sub(h) / 2,
            width: w.min(alan.width),
            height: h.min(alan.height),
        };
        let (evet, evet_e, hayir, hayir_e) = onay_tuslari(d);
        let satirlar = vec![
            Line::raw(""),
            Line::styled(bilgi, Style::new().fg(rgb(ACIK)).bold()),
            Line::raw(""),
            Line::from(vec![
                tus_kapagi(evet.to_string()),
                Span::styled(format!(" {evet_e}    "), Style::new().fg(Color::Gray)),
                tus_kapagi(hayir.to_string()),
                Span::styled(format!(" {hayir_e}"), Style::new().fg(Color::Gray)),
            ]),
        ];
        let blok = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::new().fg(Color::LightRed))
            .title(
                Line::from(t(" alarm silinsin mi? ", " delete this alarm? "))
                    .fg(Color::LightRed)
                    .bold(),
            );
        f.render_widget(Clear, kutu);
        f.render_widget(
            Paragraph::new(satirlar)
                .alignment(Alignment::Center)
                .block(blok),
            kutu,
        );
    }

    /// Ortada logo; iki yanda aynı büyük rakam fontuyla solda tarih, sağda
    /// saat, altlarında birer sönük açıklama satırı (simetrik).
    fn ciz_baslik(&self, f: &mut Frame, alan: Rect, simdi: NaiveDateTime, tur: LogoTuru) {
        let faz = self.baslangic.elapsed().as_secs_f32();
        let (logo, alt_yazi_var) = match tur {
            LogoTuru::Buyuk => (sanat::buyuk_logo(faz), true),
            LogoTuru::Orta => (sanat::logo(faz, false), true),
            LogoTuru::Kucuk => (sanat::logo(faz, true), false),
        };
        let logo_w = logo.iter().map(Line::width).max().unwrap_or(0) as u16;
        let logo_h = logo.len() as u16;

        let mut orta = vec![Line::raw("")];
        orta.extend(logo);
        if alt_yazi_var {
            orta.push(Line::raw(""));
            orta.push(Line::styled(
                format!("systemd --user · v{}", env!("CARGO_PKG_VERSION")),
                Style::new().fg(CIZGI),
            ));
        }
        f.render_widget(Paragraph::new(orta).alignment(Alignment::Center), alan);

        let yan_w = alan.width.saturating_sub(logo_w) / 2;
        if tur == LogoTuru::Kucuk || yan_w < sanat::saat_genisligi() + 8 {
            return;
        }
        let d = dil();
        let aciklama = Style::new().fg(CIZGI);

        // Sağ: tek büyük sayı saat; altında yazıyla tarih ve sıradaki alarm
        // (boyut farkı, hangisinin saat hangisinin tarih olduğunu ilk bakışta belli eder).
        let mut sag = sanat::saat(simdi);
        sag.push(Line::raw(""));
        sag.push(Line::styled(
            sanat::tarih_metni(simdi, d),
            Style::new().fg(rgb(ACIK)),
        ));
        sag.push(match self.alarmlar.first() {
            Some(a) => Line::from(vec![
                Span::styled(t("sıradaki alarm ", "next alarm in "), aciklama),
                Span::styled(
                    zaman::kalan_metin(zaman::kalan_sn(a.zaman, simdi), d),
                    Style::new().fg(rgb(VURGU)).bold(),
                ),
            ]),
            None => Line::styled(t("sırada alarm yok", "no alarms scheduled"), aciklama),
        });

        // Sol: penguen. İki blok da logonun yüksekliğine göre dikeyde ortalanır.
        let sol = sanat::penguen(self.baslangic.elapsed().as_secs_f32());
        let kenar = 3;
        let blok_alani = |h: usize| Rect {
            x: alan.x + kenar,
            y: alan.y + 1 + logo_h.saturating_sub(h as u16) / 2,
            width: yan_w.saturating_sub(kenar + 2),
            height: (h as u16).min(alan.height.saturating_sub(1)),
        };
        let sol_alan = blok_alani(sol.len());
        let sag_alan = Rect {
            x: alan.right().saturating_sub(yan_w) + 2,
            ..blok_alani(sag.len())
        };
        f.render_widget(Paragraph::new(sol), sol_alan);
        f.render_widget(Paragraph::new(sag).alignment(Alignment::Right), sag_alan);
    }

    fn ciz_liste(&mut self, f: &mut Frame, alan: Rect, simdi: NaiveDateTime) {
        let d = dil();
        let blok = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Style::new().fg(CIZGI))
            .title(Line::from(vec![
                Span::styled(
                    format!(" {} ", t("alarmlar", "alarms")),
                    Style::new().fg(rgb(ACIK)).bold(),
                ),
                Span::styled(
                    format!("{} ", self.alarmlar.len()),
                    Style::new().fg(rgb(VURGU)).bold(),
                ),
            ]))
            .title(
                Line::from(Span::styled(
                    " systemctl --user list-timers 'tunu-*' ",
                    Style::new().fg(CIZGI),
                ))
                .right_aligned(),
            );

        if self.alarmlar.is_empty() {
            let ic = blok.inner(alan);
            f.render_widget(blok, alan);
            let orta = Rect {
                y: ic.y + ic.height.saturating_sub(1) / 2,
                height: 1,
                ..ic
            };
            let (yeni_tus, ..) = liste_kisayollari(d)[0];
            f.render_widget(
                Paragraph::new(Line::from(vec![
                    Span::styled(
                        t(
                            "bekleyen alarm yok · kurmak için ",
                            "no pending alarms · press ",
                        ),
                        Style::new().fg(Color::Gray),
                    ),
                    tus_kapagi(yeni_tus.to_string()),
                    Span::styled(t("", " to add one"), Style::new().fg(Color::Gray)),
                ]))
                .alignment(Alignment::Center),
                orta,
            );
            return;
        }

        let satirlar = self.alarmlar.iter().map(|a| {
            let kalan = zaman::kalan_sn(a.zaman, simdi);
            let renk = match kalan {
                0 => Color::LightRed,
                1..=60 => rgb(VURGU),
                _ => Color::Gray,
            };
            Row::new(vec![
                Line::from(format!("#{}", a.id)).fg(CIZGI),
                Line::from(zaman::goster(a.zaman, simdi, d)).fg(rgb(ACIK)),
                Line::from(zaman::kalan_metin(kalan, d))
                    .right_aligned()
                    .fg(renk),
                Line::from(a.mesaj.clone()),
            ])
        });
        let basliklar = dm!(
            d,
            ["#", "zaman", "kalan", "mesaj"],
            ["#", "time", "left", "message"]
        );
        let tablo = Table::new(
            satirlar,
            [
                Constraint::Length(4),
                Constraint::Length(19),
                Constraint::Length(9),
                Constraint::Fill(1),
            ],
        )
        .column_spacing(2)
        .header(Row::new(basliklar).style(Style::new().fg(CIZGI).add_modifier(Modifier::ITALIC)))
        .row_highlight_style(Style::new().bg(SECILI_ZEMIN).add_modifier(Modifier::BOLD))
        .highlight_symbol(Line::from(" ▶ ").fg(rgb(VURGU)))
        .highlight_spacing(HighlightSpacing::Always)
        .block(blok);
        f.render_stateful_widget(tablo, alan, &mut self.secim);
    }
}

fn tus_kapagi(tus: String) -> Span<'static> {
    Span::styled(
        format!(" {tus} "),
        Style::new().fg(rgb(VURGU)).bg(TUS_ZEMIN).bold(),
    )
}

/// Yazarken alt satırda gösterilen önizleme. Düzenlemede mesaj boşsa eski
/// mesaj gösterilir (kaydedince de o kalır).
fn onizleme(metin: &str, eski: Option<&alarm::Alarm>, simdi: NaiveDateTime) -> Line<'static> {
    let d = dil();
    if metin.trim().is_empty() {
        return Line::from(t(
            " yeni zaman yaz; mesaj yazmazsan eskisi kalır",
            " type a new time; the message is kept if you leave it out",
        ))
        .dim();
    }
    match zaman::ayristir(metin, simdi, d) {
        Ok(a) => {
            let mesaj = match eski {
                Some(e) if !a.mesaj_verildi => e.mesaj.clone(),
                _ => a.mesaj,
            };
            let kalan = zaman::kalan_metin(zaman::kalan_sn(a.zaman, simdi), d);
            let mut s = vec![
                Span::raw(" ▸ "),
                Span::raw(zaman::goster(a.zaman, simdi, d)).bold(),
                Span::raw(format!(
                    " ({}) · {mesaj}",
                    dm!(d, format!("{kalan} sonra"), format!("in {kalan}"))
                )),
            ];
            if let Some(n) = a.not {
                s.push(Span::raw(format!("  ({n})")).fg(rgb(VURGU)));
            }
            Line::from(s).fg(Color::LightGreen)
        }
        Err(e) => Line::from(format!(" {e}")).dim(),
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn kisayollar_cakismaz_ve_etiketle_uyumlu() {
        for d in [Dil::Tr, Dil::En] {
            let k = liste_kisayollari(d);
            for (i, (a, ..)) in k.iter().enumerate() {
                assert!(
                    k[i + 1..].iter().all(|(b, ..)| a != b),
                    "{d:?}: {a} iki kez"
                );
                // gezinme/dil tuşlarıyla çakışmasın
                assert!(!"jkl".contains(*a), "{d:?}: {a}");
            }
            // Her etiket kendi tuşuyla başlar (y→yeni, n→new …).
            for (tus, _, etiket) in k {
                assert!(etiket.starts_with(tus), "{d:?}: {tus} / {etiket}");
            }
            let (e, ee, h, he) = onay_tuslari(d);
            assert!(ee.starts_with(e) && he.starts_with(h));
        }
    }
}
