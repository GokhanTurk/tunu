//! Tek satırlık metin düzenleyici (imleç karakter indisiyle tutulur).

#[derive(Debug, Default, Clone)]
pub struct Girdi {
    metin: String,
    /// Karakter (bayt değil) indisi; 0..=karakter sayısı.
    imlec: usize,
}

impl Girdi {
    /// Metni yükler, imleci sona koyar.
    pub fn yeni(metin: &str) -> Self {
        Girdi {
            metin: metin.to_string(),
            imlec: metin.chars().count(),
        }
    }

    pub fn metin(&self) -> &str {
        &self.metin
    }

    /// (imleçten önce, imleçteki karakter, sonrası)
    pub fn parcalar(&self) -> (&str, Option<char>, &str) {
        let b = self.bayt(self.imlec);
        let mut kalan = self.metin[b..].chars();
        let c = kalan.next();
        (&self.metin[..b], c, kalan.as_str())
    }

    fn uzunluk(&self) -> usize {
        self.metin.chars().count()
    }

    fn bayt(&self, karakter: usize) -> usize {
        self.metin
            .char_indices()
            .nth(karakter)
            .map_or(self.metin.len(), |(i, _)| i)
    }

    fn karakter(&self, i: usize) -> Option<char> {
        self.metin.chars().nth(i)
    }

    pub fn yaz(&mut self, c: char) {
        let b = self.bayt(self.imlec);
        self.metin.insert(b, c);
        self.imlec += 1;
    }

    pub fn geri_sil(&mut self) {
        if self.imlec > 0 {
            self.imlec -= 1;
            let b = self.bayt(self.imlec);
            self.metin.remove(b);
        }
    }

    pub fn ileri_sil(&mut self) {
        if self.imlec < self.uzunluk() {
            let b = self.bayt(self.imlec);
            self.metin.remove(b);
        }
    }

    pub fn sol(&mut self) {
        self.imlec = self.imlec.saturating_sub(1);
    }

    pub fn sag(&mut self) {
        self.imlec = (self.imlec + 1).min(self.uzunluk());
    }

    pub fn basa(&mut self) {
        self.imlec = 0;
    }

    pub fn sona(&mut self) {
        self.imlec = self.uzunluk();
    }

    /// Önceki kelimenin başı (boşlukları atlayıp kelimeyi geçer).
    fn onceki_kelime(&self) -> usize {
        let mut i = self.imlec;
        while i > 0 && self.karakter(i - 1).is_some_and(char::is_whitespace) {
            i -= 1;
        }
        while i > 0 && self.karakter(i - 1).is_some_and(|c| !c.is_whitespace()) {
            i -= 1;
        }
        i
    }

    fn sonraki_kelime(&self) -> usize {
        let n = self.uzunluk();
        let mut i = self.imlec;
        while i < n && self.karakter(i).is_some_and(char::is_whitespace) {
            i += 1;
        }
        while i < n && self.karakter(i).is_some_and(|c| !c.is_whitespace()) {
            i += 1;
        }
        i
    }

    pub fn kelime_sol(&mut self) {
        self.imlec = self.onceki_kelime();
    }

    pub fn kelime_sag(&mut self) {
        self.imlec = self.sonraki_kelime();
    }

    /// İmleçten önceki kelimeyi siler (Ctrl+W).
    pub fn kelime_sil(&mut self) {
        let bas = self.onceki_kelime();
        let (b0, b1) = (self.bayt(bas), self.bayt(self.imlec));
        self.metin.replace_range(b0..b1, "");
        self.imlec = bas;
    }

    /// İmleçten başa kadar siler (Ctrl+U).
    pub fn basa_kadar_sil(&mut self) {
        let b = self.bayt(self.imlec);
        self.metin.replace_range(..b, "");
        self.imlec = 0;
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn turkce_karakterlerle_duzenleme() {
        let mut g = Girdi::yeni("çay iç");
        assert_eq!(g.parcalar(), ("çay iç", None, ""));
        g.sol();
        g.sol();
        g.yaz('ş');
        assert_eq!(g.metin(), "çay şiç");
        assert_eq!(g.parcalar(), ("çay ş", Some('i'), "ç"));
        g.geri_sil();
        g.ileri_sil();
        assert_eq!(g.metin(), "çay ç");
        g.basa();
        g.ileri_sil();
        assert_eq!(g.metin(), "ay ç");
        g.sona();
        g.sag();
        g.yaz('!');
        assert_eq!(g.metin(), "ay ç!");
    }

    #[test]
    fn kelime_islemleri() {
        let mut g = Girdi::yeni("yarın 09:00  sunucu bakımı");
        g.kelime_sil();
        assert_eq!(g.metin(), "yarın 09:00  sunucu ");
        g.kelime_sol();
        g.kelime_sol();
        assert_eq!(g.parcalar().0, "yarın ");
        g.kelime_sil();
        assert_eq!(g.metin(), "09:00  sunucu ");
        g.kelime_sag();
        assert_eq!(g.parcalar().0, "09:00");
        g.basa_kadar_sil();
        assert_eq!(g.metin(), "  sunucu ");
        g.basa();
        g.kelime_sil();
        assert_eq!(g.metin(), "  sunucu ");
    }
}
