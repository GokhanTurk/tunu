//! Arayüz dili (Türkçe / English).
//!
//! Seçim sırası: `TUNU_LANG` ortam değişkeni, kayıtlı ayar
//! (`~/.config/tunu/lang`), sistem dili (`LC_ALL`, `LC_MESSAGES`, `LANG`),
//! İngilizce.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dil {
    Tr,
    En,
}

impl Dil {
    pub fn ayristir(s: &str) -> Option<Dil> {
        match s.trim().to_lowercase().as_str() {
            "tr" | "turkce" | "türkçe" | "turkish" => Some(Dil::Tr),
            "en" | "english" | "ingilizce" => Some(Dil::En),
            _ => None,
        }
    }

    pub fn kod(self) -> &'static str {
        match self {
            Dil::Tr => "tr",
            Dil::En => "en",
        }
    }

    pub fn diger(self) -> Dil {
        match self {
            Dil::Tr => Dil::En,
            Dil::En => Dil::Tr,
        }
    }
}

/// Etkin dile göre Türkçe ya da İngilizce değeri seçer.
#[macro_export]
macro_rules! dm {
    ($dil:expr, $tr:expr, $en:expr $(,)?) => {
        match $dil {
            $crate::dil::Dil::Tr => $tr,
            $crate::dil::Dil::En => $en,
        }
    };
}

const BELIRSIZ: u8 = u8::MAX;
static SECILI: AtomicU8 = AtomicU8::new(BELIRSIZ);

/// Etkin dil (ilk çağrıda algılanır).
pub fn dil() -> Dil {
    match SECILI.load(Ordering::Relaxed) {
        0 => Dil::Tr,
        1 => Dil::En,
        _ => {
            let d = algila();
            ayarla(d);
            d
        }
    }
}

pub fn ayarla(d: Dil) {
    SECILI.store(d as u8, Ordering::Relaxed);
}

/// Sabit metinler için kısayol.
pub fn t(tr: &'static str, en: &'static str) -> &'static str {
    dm!(dil(), tr, en)
}

fn ayar_yolu() -> PathBuf {
    crate::alarm::xdg("XDG_CONFIG_HOME", ".config").join("tunu/lang")
}

fn algila() -> Dil {
    if let Some(d) = std::env::var("TUNU_LANG")
        .ok()
        .and_then(|v| Dil::ayristir(&v))
    {
        return d;
    }
    if let Some(d) = std::fs::read_to_string(ayar_yolu())
        .ok()
        .and_then(|v| Dil::ayristir(&v))
    {
        return d;
    }
    for anahtar in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = std::env::var(anahtar)
            && !v.is_empty()
        {
            return if v.to_lowercase().starts_with("tr") {
                Dil::Tr
            } else {
                Dil::En
            };
        }
    }
    Dil::En
}

/// Komut ve anahtar kelime karşılaştırması için Türkçe karakterleri ASCII'ye
/// katlar ve küçültür: `Düzenle` → `duzenle`, `YARIN` → `yarin`. Birleşik
/// aksan işaretleri (NFD girdi, ör. `u` + U+0308) atılır.
pub fn katla(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .filter(|c| !('\u{0300}'..='\u{036F}').contains(c))
        .map(|c| match c {
            'ç' => 'c',
            'ğ' => 'g',
            'ı' => 'i',
            'ö' => 'o',
            'ş' => 's',
            'ü' => 'u',
            'â' => 'a',
            'î' => 'i',
            'û' => 'u',
            c => c,
        })
        .collect()
}

/// Dili kaydeder ve etkinleştirir.
pub fn kaydet(d: Dil) -> Result<(), String> {
    let yol = ayar_yolu();
    if let Some(ust) = yol.parent() {
        std::fs::create_dir_all(ust).map_err(|e| format!("{}: {e}", ust.display()))?;
    }
    std::fs::write(&yol, format!("{}\n", d.kod()))
        .map_err(|e| format!("{}: {e}", yol.display()))?;
    ayarla(d);
    Ok(())
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn katlama() {
        assert_eq!(katla("düzenle"), "duzenle");
        assert_eq!(katla("Düzenle"), "duzenle");
        assert_eq!(katla("du\u{0308}zenle"), "duzenle"); // NFD
        assert_eq!(katla("YARIN"), "yarin");
        assert_eq!(katla("yarın"), "yarin");
        assert_eq!(katla("İptal"), "iptal");
        assert_eq!(katla("güncelle"), "guncelle");
        assert_eq!(katla("Gün"), "gun");
    }
}
