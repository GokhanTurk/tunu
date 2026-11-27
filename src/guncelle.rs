//! `tunu update`: GitHub'daki son sürümü denetler, onay alıp kurar.
//!
//! Kurulum yöntemi çalışan ikilinin yerine göre seçilir: `~/.cargo/bin`
//! altındaysa `cargo install`, değilse tek satırlık kurucu (`~/.local/bin`).
//! Kurulumdan sonra bekleyen alarmların unit dosyaları yeni ikiliye bağlanır.

use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

use crate::dil::{Dil, dil, t};
use crate::dm;

const DEPO: &str = "GokhanTurk/tunu";

enum Yontem {
    Cargo,
    Kurucu,
}

pub fn calistir() -> Result<(), String> {
    let d = dil();
    let mevcut = env!("CARGO_PKG_VERSION");
    println!(
        "{}",
        t(
            "Son sürüm denetleniyor…",
            "Checking for the latest release…"
        )
    );
    let Some(son) = son_surum()? else {
        println!(
            "{}",
            t(
                "GitHub'da henüz yayınlanmış bir sürüm yok.",
                "No release has been published on GitHub yet."
            )
        );
        return Ok(());
    };
    if !daha_yeni(mevcut, &son) {
        println!(
            "{}",
            dm!(
                d,
                format!("tunu güncel (v{mevcut})."),
                format!("tunu is up to date (v{mevcut}).")
            )
        );
        return Ok(());
    }

    let (yontem, hedef) = yontem_ve_hedef();
    let nasil = match yontem {
        Yontem::Cargo => "cargo install",
        Yontem::Kurucu => t("tek satırlık kurucu", "one-line installer"),
    };
    println!(
        "{}",
        dm!(
            d,
            format!(
                "Yeni sürüm: v{mevcut} → v{son}\nKurulum: {nasil} → {}",
                hedef.display()
            ),
            format!(
                "New release: v{mevcut} → v{son}\nInstall: {nasil} → {}",
                hedef.display()
            )
        )
    );
    if !onay_al(d)? {
        println!("{}", t("Güncelleme iptal edildi.", "Update cancelled."));
        return Ok(());
    }

    let durum = match yontem {
        Yontem::Cargo => Command::new("cargo")
            .args(["install", "--locked", "--force", "--git"])
            .arg(format!("https://github.com/{DEPO}"))
            .args(["--tag", &format!("v{son}")])
            .status(),
        Yontem::Kurucu => Command::new("sh")
            .arg("-c")
            .arg(format!(
                "curl --proto '=https' --tlsv1.2 -LsSf \
                 https://github.com/{DEPO}/releases/download/v{son}/tunu-installer.sh | sh"
            ))
            .status(),
    }
    .map_err(|e| e.to_string())?;
    if !durum.success() {
        return Err(t("kurulum başarısız oldu", "installation failed").into());
    }

    // Bekleyen alarmlar yeni ikiliyi çağırsın (yol değişmiş olabilir).
    let onarildi = Command::new(&hedef)
        .arg("_onar")
        .stdin(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if !onarildi {
        eprintln!(
            "tunu: {}",
            t(
                "bekleyen alarmlar yeni sürüme bağlanamadı; `tunu l` ile kontrol edip gerekirse yeniden kur",
                "pending alarms could not be moved to the new version; check them with `tunu ls` and set them again if needed"
            )
        );
    }
    println!(
        "{}",
        dm!(
            d,
            format!("tunu v{son} kuruldu."),
            format!("tunu v{son} installed.")
        )
    );
    Ok(())
}

/// GitHub'daki son sürüm (`v` öneki atılmış). Hiç sürüm yoksa `None`.
fn son_surum() -> Result<Option<String>, String> {
    let cikti = Command::new("curl")
        .args(["-fsSL", "--proto", "=https", "--tlsv1.2"])
        .args(["-H", "Accept: application/vnd.github+json"])
        .arg(format!(
            "https://api.github.com/repos/{DEPO}/releases/latest"
        ))
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("curl: {e}"))?;
    if !cikti.status.success() {
        let hata = String::from_utf8_lossy(&cikti.stderr);
        if hata.contains("404") {
            return Ok(None);
        }
        return Err(format!(
            "{}: {}",
            t("GitHub'a ulaşılamadı", "could not reach GitHub"),
            hata.trim()
        ));
    }
    Ok(etiket_bul(&String::from_utf8_lossy(&cikti.stdout)))
}

/// GitHub API yanıtından `tag_name` değerini çıkarır.
fn etiket_bul(json: &str) -> Option<String> {
    let sonra = &json[json.find("\"tag_name\"")? + "\"tag_name\"".len()..];
    let deger = &sonra[sonra.find('"')? + 1..];
    let etiket = &deger[..deger.find('"')?];
    Some(etiket.trim_start_matches('v').to_string())
}

fn surum_parcalari(s: &str) -> Vec<u64> {
    s.split(['.', '-', '+'])
        .take(3)
        .map(|p| p.parse().unwrap_or(0))
        .collect()
}

fn daha_yeni(mevcut: &str, uzak: &str) -> bool {
    surum_parcalari(uzak) > surum_parcalari(mevcut)
}

fn yontem_ve_hedef() -> (Yontem, PathBuf) {
    let ev = PathBuf::from(std::env::var_os("HOME").unwrap_or_default());
    let cargo_bin = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| ev.join(".cargo"))
        .join("bin");
    let exe = std::env::current_exe().unwrap_or_default();
    if exe.starts_with(&cargo_bin) {
        (Yontem::Cargo, cargo_bin.join("tunu"))
    } else {
        (Yontem::Kurucu, ev.join(".local/bin/tunu"))
    }
}

/// Evet/hayır sorusu; varsayılan hayır. TR: `e`/`evet`, EN: `y`/`yes`.
fn onay_al(d: Dil) -> Result<bool, String> {
    print!(
        "{}",
        dm!(d, "Güncellensin mi? [e/H] ", "Update now? [y/N] ")
    );
    std::io::stdout().flush().map_err(|e| e.to_string())?;
    let mut satir = String::new();
    std::io::stdin()
        .lock()
        .read_line(&mut satir)
        .map_err(|e| e.to_string())?;
    let cevap = crate::dil::katla(satir.trim());
    Ok(match d {
        Dil::Tr => matches!(cevap.as_str(), "e" | "evet" | "y" | "yes"),
        Dil::En => matches!(cevap.as_str(), "y" | "yes"),
    })
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn surum_karsilastirma() {
        assert!(daha_yeni("0.1.0", "0.2.0"));
        assert!(daha_yeni("0.1.9", "0.1.10"));
        assert!(daha_yeni("0.9.0", "1.0.0"));
        assert!(!daha_yeni("0.2.0", "0.2.0"));
        assert!(!daha_yeni("0.2.0", "0.1.5"));
    }

    #[test]
    fn etiket_ayiklama() {
        let json = r#"{"url":"x","tag_name": "v0.3.1","name":"v0.3.1"}"#;
        assert_eq!(etiket_bul(json).as_deref(), Some("0.3.1"));
        assert_eq!(etiket_bul("{}"), None);
    }
}
