//! Writing systems: which locales read right to left, and which script a character belongs to, so a
//! render can say which font is missing.

/// Primary language subtags written right to left.
const RTL: [&str; 13] = ["ar", "arc", "ckb", "dv", "fa", "he", "iw", "ks", "ps", "sd", "ug", "ur", "yi"];

/// True when `locale` (`ar`, `he-IL`, `fa_IR`) is written right to left.
pub fn is_rtl(locale: &str) -> bool {
    let lang = locale.split(['-', '_']).next().unwrap_or("").to_ascii_lowercase();
    RTL.contains(&lang.as_str())
}

/// A script the bundled font (Latin, Greek, Cyrillic) does not cover.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Script {
    /// Arabic, Persian, Urdu.
    Arabic,
    /// Hebrew and Yiddish.
    Hebrew,
    /// Hindi, Marathi, Nepali.
    Devanagari,
    /// Bengali and Assamese.
    Bengali,
    /// Tamil.
    Tamil,
    /// Thai.
    Thai,
    /// Korean.
    Hangul,
    /// Japanese kana.
    Kana,
    /// Chinese characters (also Japanese kanji).
    Han,
}

impl Script {
    /// Display name.
    pub fn name(self) -> &'static str {
        match self {
            Script::Arabic => "Arabic",
            Script::Hebrew => "Hebrew",
            Script::Devanagari => "Devanagari",
            Script::Bengali => "Bengali",
            Script::Tamil => "Tamil",
            Script::Thai => "Thai",
            Script::Hangul => "Korean",
            Script::Kana => "Japanese",
            Script::Han => "Chinese characters",
        }
    }
}

/// The script of `c`, for the scripts in [`Script`].
pub fn script_of(c: char) -> Option<Script> {
    let u = c as u32;
    Some(match u {
        0x0600..=0x06FF | 0x0750..=0x077F | 0x08A0..=0x08FF | 0xFB50..=0xFDFF | 0xFE70..=0xFEFF => Script::Arabic,
        0x0590..=0x05FF | 0xFB1D..=0xFB4F => Script::Hebrew,
        0x0900..=0x097F | 0xA8E0..=0xA8FF => Script::Devanagari,
        0x0980..=0x09FF => Script::Bengali,
        0x0B80..=0x0BFF => Script::Tamil,
        0x0E00..=0x0E7F => Script::Thai,
        0x1100..=0x11FF | 0x3130..=0x318F | 0xAC00..=0xD7AF => Script::Hangul,
        0x3040..=0x30FF | 0x31F0..=0x31FF | 0xFF66..=0xFF9F => Script::Kana,
        0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF | 0x20000..=0x2FA1F => Script::Han,
        _ => return None,
    })
}

/// The scripts of `chars`, sorted, without duplicates, and how many characters belong to none of them.
pub fn scripts_of(chars: &[char]) -> (Vec<Script>, usize) {
    let mut v: Vec<Script> = chars.iter().filter_map(|c| script_of(*c)).collect();
    let other = chars.iter().filter(|c| script_of(**c).is_none()).count();
    v.sort();
    v.dedup();
    (v, other)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rtl_locales_and_scripts() {
        assert!(is_rtl("ar") && is_rtl("he-IL") && is_rtl("fa_IR") && is_rtl("UR"));
        assert!(!is_rtl("en") && !is_rtl("de-DE") && !is_rtl("arn"));
        assert_eq!(script_of('ب'), Some(Script::Arabic));
        assert_eq!(script_of('ש'), Some(Script::Hebrew));
        assert_eq!(script_of('한'), Some(Script::Hangul));
        assert_eq!(script_of('の'), Some(Script::Kana));
        assert_eq!(script_of('日'), Some(Script::Han));
        assert_eq!(script_of('é'), None);
        assert_eq!(scripts_of(&['日', 'の', '本', '☃']), (vec![Script::Kana, Script::Han], 1));
    }
}
