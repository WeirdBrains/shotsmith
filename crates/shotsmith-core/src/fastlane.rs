//! The fastlane layout: where `deliver` (App Store) and `supply` (Google Play) look for images, and the
//! locale names they accept. Checked against the fastlane sources and documentation (see
//! `docs/export.md`): `deliver` reads `fastlane/screenshots/LOCALE/*.png|jpg`, working out each image's device
//! from its pixel size and its order from the file name; `supply` reads
//! `fastlane/metadata/android/LOCALE/images/` for `featureGraphic.png` and a folder of screenshots per kind.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::sizes::{SizeClass, SizeSpec, Store};

/// How an export lays out its folders.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Layout {
    /// `STORE/SIZE/LOCALE/NN-SCREEN.png`.
    #[default]
    Folders,
    /// `fastlane/screenshots/LOCALE/` for deliver and `fastlane/metadata/android/LOCALE/images/` for supply.
    Fastlane,
}

impl Layout {
    /// Parses `folders` or `fastlane`.
    pub fn parse(s: &str) -> Option<Layout> {
        match s {
            "folders" => Some(Layout::Folders),
            "fastlane" => Some(Layout::Fastlane),
            _ => None,
        }
    }
}

/// The names fastlane uses for one project locale, when the automatic choice is not the one wanted.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocaleNames {
    /// The folder name under `fastlane/screenshots` (an App Store Connect language such as `en-US`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app_store: Option<String>,
    /// The folder name under `fastlane/metadata/android` (a Play language such as `en-US` or `iw-IL`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub play: Option<String>,
}

/// The languages `deliver` accepts as folder names (`FastlaneCore::Languages::ALL_LANGUAGES`).
pub const DELIVER_LANGUAGES: &[&str] = &[
    "ar-SA", "bn-BD", "ca", "cs", "da", "de-DE", "el", "en-AU", "en-CA", "en-GB", "en-US", "es-ES", "es-MX", "fi", "fr-CA", "fr-FR", "gu-IN", "he",
    "hi", "hr", "hu", "id", "it", "ja", "kn-IN", "ko", "ml-IN", "mr-IN", "ms", "nl-NL", "no", "or-IN", "pa-IN", "pl", "pt-BR", "pt-PT", "ro", "ru",
    "sk", "sl-SI", "sv", "ta-IN", "te-IN", "th", "tr", "uk", "ur-PK", "vi", "zh-Hans", "zh-Hant",
];

/// The languages Google Play takes (the list `supply` carries, with `-` where it writes `_`).
pub const PLAY_LANGUAGES: &[&str] = &[
    "af", "am", "ar", "az-AZ", "be", "bg", "bn-BD", "ca", "cs-CZ", "da-DK", "de-DE", "el-GR", "en-AU", "en-CA", "en-GB", "en-IN", "en-SG", "en-US",
    "en-ZA", "es-419", "es-ES", "es-US", "et", "eu-ES", "fa", "fi-FI", "fil", "fr-CA", "fr-FR", "gl-ES", "hi-IN", "hr", "hu-HU", "hy-AM", "id",
    "is-IS", "it-IT", "iw-IL", "ja-JP", "ka-GE", "km-KH", "kn-IN", "ko-KR", "ky-KG", "lo-LA", "lt", "lv", "mk-MK", "ml-IN", "mn-MN", "mr-IN", "ms",
    "ms-MY", "my-MM", "ne-NP", "nl-NL", "no-NO", "pl-PL", "pt-BR", "pt-PT", "rm", "ro", "ru-RU", "si-LK", "sk", "sl", "sr", "sv-SE", "sw", "ta-IN",
    "te-IN", "th", "tr-TR", "uk", "vi", "zh-CN", "zh-HK", "zh-TW", "zu",
];

/// Locale names that mean something else in fastlane's lists: (project locale, App Store, Play).
const ALIASES: &[(&str, &str, &str)] = &[
    ("zh", "zh-Hans", "zh-CN"),
    ("zh-Hans", "zh-Hans", "zh-CN"),
    ("zh-CN", "zh-Hans", "zh-CN"),
    ("zh-SG", "zh-Hans", "zh-CN"),
    ("zh-Hant", "zh-Hant", "zh-TW"),
    ("zh-TW", "zh-Hant", "zh-TW"),
    ("zh-HK", "zh-Hant", "zh-HK"),
    ("he", "he", "iw-IL"),
    ("iw", "he", "iw-IL"),
    ("nb", "no", "no-NO"),
    ("nn", "no", "no-NO"),
    ("en", "en-US", "en-US"),
    ("pt", "pt-BR", "pt-BR"),
    ("es", "es-ES", "es-ES"),
    ("es-MX", "es-MX", "es-419"),
    ("es-419", "es-MX", "es-419"),
    ("fr", "fr-FR", "fr-FR"),
    ("de", "de-DE", "de-DE"),
    ("fil", "", "fil"),
    ("tl", "", "fil"),
];

fn same(a: &str, b: &str) -> bool {
    a.replace('_', "-").eq_ignore_ascii_case(&b.replace('_', "-"))
}

/// The fastlane folder name for `locale` in `store`: the project's own choice, an exact match, a known
/// alias, or the only language in fastlane's list that starts with the locale (`ja` is `ja` for the
/// App Store and `ja-JP` for Play). A locale with a region that is not in the list (`en-NZ`) is an
/// error rather than a guess: say which folder it belongs in with `export.locale_map`.
pub fn locale_name(locale: &str, store: Store, map: &BTreeMap<String, LocaleNames>) -> Result<String, String> {
    let list = match store {
        Store::AppStore => DELIVER_LANGUAGES,
        Store::PlayStore => PLAY_LANGUAGES,
    };
    if let Some(n) = map.get(locale).and_then(|n| if store == Store::AppStore { n.app_store.as_ref() } else { n.play.as_ref() }) {
        return Ok(n.clone());
    }
    if let Some(x) = list.iter().find(|x| same(x, locale)) {
        return Ok((*x).to_string());
    }
    if let Some((_, a, p)) = ALIASES.iter().find(|(l, _, _)| same(l, locale)) {
        let n = if store == Store::AppStore { a } else { p };
        if !n.is_empty() {
            return Ok((*n).to_string());
        }
    }
    if !locale.contains(['-', '_']) {
        let prefix = locale.to_ascii_lowercase();
        let hits: Vec<&&str> = list.iter().filter(|x| x.split('-').next().is_some_and(|l| l.eq_ignore_ascii_case(&prefix))).collect();
        if let [one] = hits[..] {
            return Ok((*one).to_string());
        }
    }
    let store_name = if store == Store::AppStore { "deliver" } else { "supply" };
    Err(format!(
        "no {store_name} language folder for locale {locale:?}; name one in export.locale_map (for example {{\"{locale}\": {{\"{}\": \"...\"}}}})",
        if store == Store::AppStore { "app_store" } else { "play" }
    ))
}

/// The folder (relative to `fastlane/metadata/android/LOCALE/images`) that holds a Play size's images, or
/// `None` for the feature graphic, which is a single file.
pub fn play_folder(size: &SizeSpec) -> Option<&'static str> {
    match (size.id, size.class) {
        ("play-feature", _) => None,
        ("play-tablet-7", _) => Some("sevenInchScreenshots"),
        (_, SizeClass::Tablet) => Some("tenInchScreenshots"),
        _ => Some("phoneScreenshots"),
    }
}

/// Where a job's file goes in the fastlane layout, relative to the output folder. `n` is the 1-based
/// position among the screens at this size.
pub fn path(size: &SizeSpec, store_locale: &str, n: usize, screen: &str) -> PathBuf {
    match size.store {
        // deliver sorts every image in a locale folder by name and tells the devices apart by pixel
        // size, so the size id leads the name and the number orders the screens.
        Store::AppStore => PathBuf::from("fastlane/screenshots").join(store_locale).join(format!("{}-{n:02}-{screen}.png", size.id)),
        Store::PlayStore => {
            let images = PathBuf::from("fastlane/metadata/android").join(store_locale).join("images");
            match play_folder(size) {
                Some(f) => images.join(f).join(format!("{n:02}-{screen}.png")),
                None => images.join("featureGraphic.png"),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(l: &str, s: Store) -> Result<String, String> {
        locale_name(l, s, &BTreeMap::new())
    }

    #[test]
    fn locales_map_to_the_names_fastlane_accepts() {
        for (l, app, play) in [
            ("en", "en-US", "en-US"),
            ("en-GB", "en-GB", "en-GB"),
            ("en_gb", "en-GB", "en-GB"),
            ("de", "de-DE", "de-DE"),
            ("pt", "pt-BR", "pt-BR"),
            ("pt-PT", "pt-PT", "pt-PT"),
            ("zh-Hans", "zh-Hans", "zh-CN"),
            ("zh-Hant", "zh-Hant", "zh-TW"),
            ("he", "he", "iw-IL"),
            ("ja", "ja", "ja-JP"),
            ("ar", "ar-SA", "ar"),
            ("es", "es-ES", "es-ES"),
            ("es-MX", "es-MX", "es-419"),
            ("es-419", "es-MX", "es-419"),
            ("es-MX", "es-MX", "es-419"),
            ("nb", "no", "no-NO"),
            ("vi", "vi", "vi"),
        ] {
            let got = (name(l, Store::AppStore), name(l, Store::PlayStore));
            assert_eq!(got, (Ok(app.to_string()), Ok(play.to_string())), "{l}");
        }
    }

    #[test]
    fn unknown_regions_need_a_choice() {
        let e = name("en-NZ", Store::AppStore).unwrap_err();
        assert!(e.contains("export.locale_map"), "{e}");
        assert!(name("xx", Store::PlayStore).is_err());
        let mut m = BTreeMap::new();
        m.insert("en-NZ".to_string(), LocaleNames { app_store: Some("en-AU".into()), play: None });
        assert_eq!(locale_name("en-NZ", Store::AppStore, &m), Ok("en-AU".into()));
        assert!(locale_name("en-NZ", Store::PlayStore, &m).is_err());
    }

    #[test]
    fn paths_follow_the_deliver_and_supply_layouts() {
        let s = |id| crate::sizes::find(id).unwrap();
        assert_eq!(path(s("ios-iphone-6.9"), "en-US", 3, "map"), PathBuf::from("fastlane/screenshots/en-US/ios-iphone-6.9-03-map.png"));
        assert_eq!(path(s("play-phone"), "de-DE", 1, "today"), PathBuf::from("fastlane/metadata/android/de-DE/images/phoneScreenshots/01-today.png"));
        assert_eq!(path(s("play-tablet-7"), "en-US", 2, "a"), PathBuf::from("fastlane/metadata/android/en-US/images/sevenInchScreenshots/02-a.png"));
        assert_eq!(path(s("play-tablet-10"), "en-US", 2, "a"), PathBuf::from("fastlane/metadata/android/en-US/images/tenInchScreenshots/02-a.png"));
        assert_eq!(path(s("play-feature"), "en-US", 1, "a"), PathBuf::from("fastlane/metadata/android/en-US/images/featureGraphic.png"));
    }

    #[test]
    fn every_listed_name_is_unique() {
        for list in [DELIVER_LANGUAGES, PLAY_LANGUAGES] {
            let mut v = list.to_vec();
            v.sort_unstable();
            v.dedup();
            assert_eq!(v.len(), list.len());
        }
    }
}
