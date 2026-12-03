//! Alarm deposu ve systemd user unit'leri.
//!
//! Durumun tek kaynağı `~/.local/share/tunu/<id>` (1. satır zaman, kalanı
//! mesaj). Her alarm için `tunu-<id>.timer` + `tunu-<id>.service` yazılır;
//! service `<exe> _cal <id>` çalıştırır.

use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime};

use chrono::{Local, NaiveDateTime, TimeDelta};

use crate::dil::{dil, t};
use crate::dm;

const ZAMAN_BICIMI: &str = "%Y-%m-%d %H:%M:%S";
const SES: &str = "/usr/share/sounds/freedesktop/stereo/alarm-clock-elapsed.oga";
const LOGO: &[u8] = include_bytes!("../assets/tunu.svg");
pub const ERTELE_DK: i64 = 5;

#[derive(Debug, Clone)]
pub struct Alarm {
    pub id: u32,
    pub zaman: NaiveDateTime,
    pub mesaj: String,
}

pub(crate) fn xdg(degisken: &str, varsayilan: &str) -> PathBuf {
    match std::env::var_os(degisken).map(PathBuf::from) {
        Some(p) if p.is_absolute() => p,
        _ => PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(varsayilan),
    }
}

fn veri_dizini() -> PathBuf {
    xdg("XDG_DATA_HOME", ".local/share").join("tunu")
}
fn veri_yolu(id: u32) -> PathBuf {
    veri_dizini().join(id.to_string())
}
fn unit_dizini() -> PathBuf {
    xdg("XDG_CONFIG_HOME", ".config").join("systemd/user")
}
fn timer_adi(id: u32) -> String {
    format!("tunu-{id}.timer")
}
fn servis_adi(id: u32) -> String {
    format!("tunu-{id}.service")
}
/// systemd'nin Persistent=true için tuttuğu damga dosyası.
fn damga_yolu(id: u32) -> PathBuf {
    xdg("XDG_DATA_HOME", ".local/share").join(format!("systemd/timers/stamp-{}", timer_adi(id)))
}

fn sil_varsa(yol: PathBuf) -> Result<(), String> {
    match fs::remove_file(&yol) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(format!("{}: {e}", yol.display())),
        _ => Ok(()),
    }
}

fn systemctl(argumanlar: &[&str]) -> Result<(), String> {
    let cikti = Command::new("systemctl")
        .arg("--user")
        .args(argumanlar)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| {
            format!(
                "{}: {e}",
                t("systemctl çalıştırılamadı", "could not run systemctl")
            )
        })?;
    if cikti.status.success() {
        Ok(())
    } else {
        Err(format!(
            "systemctl --user {}: {}",
            argumanlar.join(" "),
            String::from_utf8_lossy(&cikti.stderr).trim()
        ))
    }
}

/// Service çalışıyor mu? Oneshot `_cal` bildirim beklerken `activating`
/// durumundadır; `is-active` yalnız `active` için 0 döndürdüğünden durum
/// metnine bakılır. Sorgu başarısızsa güvenli taraf: çalışıyor say.
fn servis_etkin_mi(id: u32) -> bool {
    let Ok(cikti) = Command::new("systemctl")
        .args([
            "--user",
            "show",
            "--property=ActiveState",
            "--value",
            &servis_adi(id),
        ])
        .stdin(Stdio::null())
        .output()
    else {
        return true;
    };
    let durum = String::from_utf8_lossy(&cikti.stdout);
    !matches!(durum.trim(), "inactive" | "failed")
}

pub fn oku(id: u32) -> Option<Alarm> {
    let icerik = fs::read_to_string(veri_yolu(id)).ok()?;
    let (ilk, kalan) = icerik.split_once('\n').unwrap_or((&icerik, ""));
    let zaman = NaiveDateTime::parse_from_str(ilk.trim(), ZAMAN_BICIMI).ok()?;
    Some(Alarm {
        id,
        zaman,
        mesaj: kalan.trim_end_matches('\n').to_string(),
    })
}

/// Bekleyen alarmlar, zamana göre sıralı.
pub fn liste() -> Vec<Alarm> {
    let Ok(girdiler) = fs::read_dir(veri_dizini()) else {
        return Vec::new();
    };
    let mut v: Vec<Alarm> = girdiler
        .flatten()
        .filter_map(|g| g.file_name().to_str()?.parse::<u32>().ok())
        .filter_map(oku)
        .collect();
    v.sort_by_key(|a| (a.zaman, a.id));
    v
}

/// Boştaki en küçük id'yi veri dosyasını `create_new` ile açarak kapar
/// (aynı anda iki `tunu` aynı id'yi alamaz). Service'i hâlâ çalışan
/// (bildirimi açık) bir id atlanır; yetim service dosyası temizlenir.
fn id_al() -> Result<(u32, File), String> {
    let dizin = veri_dizini();
    fs::create_dir_all(&dizin).map_err(|e| format!("{}: {e}", dizin.display()))?;
    for id in 1u32.. {
        if unit_dizini().join(servis_adi(id)).exists() {
            if servis_etkin_mi(id) || veri_yolu(id).exists() {
                continue;
            }
            sil_varsa(unit_dizini().join(servis_adi(id)))?;
        }
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(veri_yolu(id))
        {
            Ok(f) => return Ok((id, f)),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("{}: {e}", veri_yolu(id).display())),
        }
    }
    unreachable!()
}

pub fn ekle(zaman: NaiveDateTime, mesaj: &str) -> Result<Alarm, String> {
    let (id, mut dosya) = id_al()?;
    let sonuc = dosya
        .write_all(format!("{}\n{mesaj}\n", zaman.format(ZAMAN_BICIMI)).as_bytes())
        .map_err(|e| format!("{}: {e}", veri_yolu(id).display()))
        .and_then(|_| unitleri_kur(id, zaman));
    if let Err(e) = sonuc {
        let _ = temizle(id, true);
        return Err(e);
    }
    Ok(Alarm {
        id,
        zaman,
        mesaj: mesaj.to_string(),
    })
}

/// systemd unit dosyası için tırnaklı ExecStart argümanı.
fn unit_tirnak(s: &str) -> String {
    let kacik = s
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('%', "%%")
        .replace('$', "$$");
    format!("\"{kacik}\"")
}

fn unitleri_kur(id: u32, zaman: NaiveDateTime) -> Result<(), String> {
    let dizin = unit_dizini();
    fs::create_dir_all(&dizin).map_err(|e| format!("{}: {e}", dizin.display()))?;
    let exe = std::env::current_exe().map_err(|e| {
        format!(
            "{}: {e}",
            t("çalışan dosya bulunamadı", "executable not found")
        )
    })?;
    // cargo install çalışırken ikiliyi değiştirdiyse /proc/self/exe " (deleted)" ekler.
    let exe = exe.to_string_lossy();
    let exe = exe.strip_suffix(" (deleted)").unwrap_or(&exe);

    let servis = format!(
        "[Unit]\nDescription=tunu alarm #{id}\n\n[Service]\nType=oneshot\n\
         TimeoutStartSec=infinity\nExecStart={} _cal {id}\n",
        unit_tirnak(exe)
    );
    let timer = format!(
        "[Unit]\nDescription=tunu alarm #{id}\n\n[Timer]\nOnCalendar={}\nAccuracySec=1s\n\
         Persistent=true\nUnit={}\n\n[Install]\nWantedBy=timers.target\n",
        zaman.format(ZAMAN_BICIMI),
        servis_adi(id)
    );
    for (ad, icerik) in [(servis_adi(id), servis), (timer_adi(id), timer)] {
        let yol = dizin.join(ad);
        fs::write(&yol, icerik).map_err(|e| format!("{}: {e}", yol.display()))?;
    }

    // Damgayı şimdiden (1 sn geriye) yaz: systemd takvimi damgadan itibaren
    // hesaplar; böylece etkinleştirme anında zaman geçmiş olsa bile (ya da
    // makine kapalıyken kaçırılsa) alarm hemen çalar, kaybolmaz.
    let damga = damga_yolu(id);
    if let Some(ust) = damga.parent() {
        let _ = fs::create_dir_all(ust);
    }
    if let Ok(f) = File::create(&damga) {
        let _ = f.set_modified(SystemTime::now() - Duration::from_secs(1));
    }

    systemctl(&["daemon-reload"])?;
    systemctl(&["enable", "--now", &timer_adi(id)])
}

/// Timer'ı durdurur, dosyaları siler. `servis_de` false ise service dosyası
/// kalır (çalışan `_cal`'ın kendi dosyası; sonunda o siler).
fn temizle(id: u32, servis_de: bool) -> Result<(), String> {
    let _ = systemctl(&["disable", "--now", &timer_adi(id)]);
    let dizin = unit_dizini();
    sil_varsa(dizin.join("timers.target.wants").join(timer_adi(id)))?;
    sil_varsa(dizin.join(timer_adi(id)))?;
    if servis_de {
        sil_varsa(dizin.join(servis_adi(id)))?;
    }
    sil_varsa(damga_yolu(id))?;
    sil_varsa(veri_yolu(id))?;
    systemctl(&["daemon-reload"])
}

fn yok_hatasi(id: u32) -> String {
    dm!(
        dil(),
        format!("#{id} diye bir alarm yok"),
        format!("no alarm with id #{id}")
    )
}

pub fn sil(id: u32) -> Result<(), String> {
    if !veri_yolu(id).exists() {
        return Err(yok_hatasi(id));
    }
    temizle(id, true)
}

/// Var olan alarmın zamanını/mesajını değiştirir; id aynı kalır.
pub fn guncelle(id: u32, zaman: NaiveDateTime, mesaj: &str) -> Result<Alarm, String> {
    // create yok: alarm bu arada çaldıysa/silindiyse veri dosyası yeniden
    // yaratılıp timer'sız yetim kayıt oluşmasın.
    let mut dosya = OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(veri_yolu(id))
        .map_err(|_| {
            dm!(
                dil(),
                format!("#{id} artık yok (çalmış ya da silinmiş olabilir)"),
                format!("#{id} no longer exists (it may have fired or been deleted)")
            )
        })?;
    dosya
        .write_all(format!("{}\n{mesaj}\n", zaman.format(ZAMAN_BICIMI)).as_bytes())
        .map_err(|e| format!("{}: {e}", veri_yolu(id).display()))?;
    unitleri_kur(id, zaman)?;
    // Etkin timer yeni OnCalendar'ı restart ile alır.
    systemctl(&["restart", &timer_adi(id)])?;
    Ok(Alarm {
        id,
        zaman,
        mesaj: mesaj.to_string(),
    })
}

/// Düzenleme girdisini (`yarın 10:00 [mesaj]`, `10dk`…) uygular. Mesaj
/// yazılmadıysa eski mesaj korunur. Dönüş: güncel alarm + kaydırma notu.
pub fn duzenle(
    id: u32,
    girdi: &str,
    simdi: NaiveDateTime,
) -> Result<(Alarm, Option<String>), String> {
    let eski = oku(id).ok_or_else(|| yok_hatasi(id))?;
    let a = crate::zaman::ayristir(girdi, simdi, dil())?;
    let mesaj = if a.mesaj_verildi { a.mesaj } else { eski.mesaj };
    Ok((guncelle(id, a.zaman, &mesaj)?, a.not))
}

/// Bekleyen alarmların unit dosyalarını çalışan ikilinin yoluyla yeniden
/// yazar. Güncelleme ikiliyi başka bir yola kurduğunda (`tunu update`)
/// alarmların eski yolu çağırmaması için kullanılır.
pub fn onar() -> Result<usize, String> {
    let liste = liste();
    for a in &liste {
        unitleri_kur(a.id, a.zaman)?;
    }
    Ok(liste.len())
}

/// Timer'ın çalıştırdığı gizli alt komut: bildir, çal, gerekirse ertele, temizle.
pub fn cal(id: u32) -> Result<(), String> {
    let alarm = oku(id);
    // Önce kaydı sil: bildirim saatlerce açık kalabilir, listede görünmesin.
    let mut sonuc = temizle(id, false);
    if let Some(a) = alarm {
        let ses = ses_cal();
        let secim = bildir(&a);
        if let Some(mut s) = ses {
            let _ = s.kill();
            let _ = s.wait();
        }
        let kurulum = match secim.as_deref() {
            Some("ertele") => Some(
                ekle(
                    Local::now().naive_local() + TimeDelta::minutes(ERTELE_DK),
                    &a.mesaj,
                )
                .map(|_| ()),
            ),
            Some("elle") => sure_sor(&a).map(|g| elle_ertele(&a, g)),
            _ => None,
        };
        if let Some(Err(e)) = kurulum {
            let _ = Command::new("notify-send")
                .args(["-u", "critical", "-a", "tunu"])
                .args([t("Erteleme kurulamadı", "Could not snooze"), &e])
                .status();
            sonuc = Err(e);
        }
    }
    sil_varsa(unit_dizini().join(servis_adi(id)))?;
    systemctl(&["daemon-reload"])?;
    sonuc
}

/// Elle girilen süreyle erteler; mesaj yazılmadıysa eski mesaj kalır.
/// Kurulan zamanı kısa bir bildirimle doğrular (ör. geçmiş saat yarına kaydıysa).
fn elle_ertele(a: &Alarm, g: crate::zaman::Ayrisim) -> Result<(), String> {
    let mesaj = if g.mesaj_verildi {
        g.mesaj
    } else {
        a.mesaj.clone()
    };
    let yeni = ekle(g.zaman, &mesaj)?;
    let simdi = Local::now().naive_local();
    let mut govde = format!(
        "#{} · {}",
        yeni.id,
        crate::zaman::goster(yeni.zaman, simdi, dil())
    );
    if let Some(not) = g.not {
        govde.push('\n');
        govde.push_str(&not);
    }
    let _ = Command::new("notify-send")
        .args(["-a", "tunu", "-t", "5000", "-i", &logo_yolu()])
        .args([t("Ertelendi", "Snoozed"), &govde])
        .stdin(Stdio::null())
        .status();
    Ok(())
}

/// Kullanılabilir giriş kutusu aracı: önce kdialog, yoksa zenity.
fn diyalog_araci() -> Option<&'static str> {
    let path = std::env::var_os("PATH")?;
    ["kdialog", "zenity"]
        .into_iter()
        .find(|arac| std::env::split_paths(&path).any(|d| d.join(arac).is_file()))
}

/// Erteleme süresini boş bir giriş kutusuyla sorar. Girdi ayrıştırılamazsa
/// hata metniyle yeniden sorar; iptal edilirse ya da araç yoksa None.
fn sure_sor(a: &Alarm) -> Option<crate::zaman::Ayrisim> {
    let arac = diyalog_araci()?;
    let ornek = t(
        "Ne zaman? (ör. 20dk, 1s30dk, 15:30, yarın 09:00)\nİsterseniz ardından yeni mesaj yazın.",
        "When? (e.g. 20m, 1h30m, 15:30, tomorrow 09:00)\nOptionally follow with a new message.",
    );
    let mut hata: Option<String> = None;
    loop {
        let mut metin = format!("{}\n\n{ornek}", a.mesaj);
        if let Some(h) = &hata {
            metin = format!("{metin}\n\n⚠ {h}");
        }
        let mut komut = Command::new(arac);
        if arac == "kdialog" {
            komut
                .args(["--title", "tunu", "--icon", &logo_yolu()])
                .args(["--ok-label", t("Ertele", "Snooze")])
                .args(["--inputbox", &metin, ""]);
        } else {
            komut.args(["--entry", "--title", "tunu", "--text", &metin]);
        }
        let cikti = komut
            .stdin(Stdio::null())
            .stderr(Stdio::null())
            .output()
            .ok()?;
        if !cikti.status.success() {
            return None;
        }
        let girdi = String::from_utf8_lossy(&cikti.stdout).trim().to_string();
        match crate::zaman::ayristir(&girdi, Local::now().naive_local(), dil()) {
            Ok(g) => return Some(g),
            Err(e) => hata = Some(e),
        }
    }
}

fn ses_cal() -> Option<std::process::Child> {
    if !std::path::Path::new(SES).exists() {
        return None;
    }
    ["pw-play", "paplay"].iter().find_map(|oynatici| {
        Command::new(oynatici)
            .arg(SES)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .ok()
    })
}

/// Gömülü logoyu ikon dizinine yazar (yoksa ya da eskiyse), yolunu döndürür.
/// Yazılamazsa tema ikonuna düşülür.
fn logo_yolu() -> String {
    let yol = xdg("XDG_DATA_HOME", ".local/share").join("icons/hicolor/scalable/apps/tunu.svg");
    if fs::read(&yol).ok().as_deref() != Some(LOGO) {
        let yazildi = yol.parent().is_some_and(|u| fs::create_dir_all(u).is_ok())
            && fs::write(&yol, LOGO).is_ok();
        if !yazildi {
            return "alarm-symbolic".into();
        }
    }
    yol.to_string_lossy().into_owned()
}

/// Bildirimi gösterir, seçilen eylemin adını döndürür (kapatılırsa None).
fn bildir(a: &Alarm) -> Option<String> {
    let govde = format!("#{} · {}", a.id, a.zaman.format("%H:%M"));
    let ertele = dm!(
        dil(),
        format!("ertele={ERTELE_DK}dk ertele"),
        format!("ertele=Snooze {ERTELE_DK}m")
    );
    let tamam = format!("tamam={}", t("Tamam", "OK"));
    let elle = format!("elle={}", t("Süre yaz…", "Custom time…"));
    let mut eylemler = vec!["-A", &ertele];
    if diyalog_araci().is_some() {
        eylemler.extend(["-A", &elle]);
    }
    eylemler.extend(["-A", &tamam]);
    let cikti = Command::new("notify-send")
        .args(["-u", "critical", "-a", "tunu", "-i", &logo_yolu()])
        .args(eylemler)
        .arg(&a.mesaj)
        .arg(govde)
        .stdin(Stdio::null())
        .output()
        .ok()?;
    let secim = String::from_utf8_lossy(&cikti.stdout).trim().to_string();
    (!secim.is_empty()).then_some(secim)
}
