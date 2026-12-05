//! The store size catalog. Sizes are data: each entry records the official source it was checked against.
//! Keep this file and `docs/store-sizes.md` in step.

use serde::Serialize;

/// Date the catalog was last checked against the stores' documentation.
pub const VERIFIED: &str = "2026-12-05";

/// Apple's screenshot specifications page.
pub const APPLE_SOURCE: &str = "https://developer.apple.com/help/app-store-connect/reference/app-information/screenshot-specifications/";
/// Google's preview assets help page.
pub const GOOGLE_SOURCE: &str = "https://support.google.com/googleplay/android-developer/answer/9866151";

/// Which store a size is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Store {
    /// Apple App Store.
    AppStore,
    /// Google Play.
    PlayStore,
}

impl Store {
    /// Directory name used in the output tree and on the command line.
    pub const fn dir(self) -> &'static str {
        match self {
            Store::AppStore => "app-store",
            Store::PlayStore => "play-store",
        }
    }

    /// Parses `app-store` or `play-store`.
    pub fn parse(s: &str) -> Option<Store> {
        [Store::AppStore, Store::PlayStore].into_iter().find(|st| st.dir() == s)
    }
}

/// The kind of device a size is for. Screens pick their screenshot by class.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SizeClass {
    /// Phones.
    Phone,
    /// Tablets.
    Tablet,
    /// Wide canvases: the Play feature graphic and Mac.
    Wide,
}

impl SizeClass {
    /// Name used in project files.
    pub const fn name(self) -> &'static str {
        match self {
            SizeClass::Phone => "phone",
            SizeClass::Tablet => "tablet",
            SizeClass::Wide => "wide",
        }
    }
}

/// One exportable image size.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct SizeSpec {
    /// Stable id, used on the command line and in project files.
    pub id: &'static str,
    /// The store this size belongs to.
    pub store: Store,
    /// Human description.
    pub label: &'static str,
    /// Device class.
    pub class: SizeClass,
    /// Width in pixels in portrait (or the only orientation).
    pub width: u32,
    /// Height in pixels in portrait (or the only orientation).
    pub height: u32,
    /// True for sizes that exist in one landscape orientation only (the feature graphic, Mac).
    pub landscape_only: bool,
    /// True when screens do not render at this size unless they name it in their `sizes` list.
    pub opt_in: bool,
    /// True when part of the default export set.
    pub default: bool,
    /// Where the size was checked.
    pub source: &'static str,
}

impl SizeSpec {
    /// Pixel dimensions for the requested orientation.
    pub fn dims(&self, landscape: bool) -> (u32, u32) {
        if self.landscape_only {
            (self.width, self.height)
        } else if landscape {
            (self.height, self.width)
        } else {
            (self.width, self.height)
        }
    }

    /// True if `name` selects this size: its id, its class name or its store directory.
    pub fn matches(&self, name: &str) -> bool {
        self.id == name || self.class.name() == name || self.store.dir() == name
    }
}

const fn size(id: &'static str, store: Store, label: &'static str, class: SizeClass, width: u32, height: u32, default: bool) -> SizeSpec {
    let source = match store {
        Store::AppStore => APPLE_SOURCE,
        Store::PlayStore => GOOGLE_SOURCE,
    };
    SizeSpec { id, store, label, class, width, height, landscape_only: false, opt_in: false, default, source }
}

/// Every size Shotsmith can export.
pub const CATALOG: &[SizeSpec] = &[
    size("ios-iphone-6.9", Store::AppStore, "iPhone 6.9-inch display class", SizeClass::Phone, 1320, 2868, true),
    size("ios-iphone-6.5", Store::AppStore, "iPhone 6.5-inch display class", SizeClass::Phone, 1284, 2778, true),
    size("ios-iphone-6.3", Store::AppStore, "iPhone 6.3-inch display class", SizeClass::Phone, 1206, 2622, false),
    size("ios-iphone-5.5", Store::AppStore, "iPhone 5.5-inch display class", SizeClass::Phone, 1242, 2208, false),
    size("ios-ipad-13", Store::AppStore, "iPad 13-inch display", SizeClass::Tablet, 2064, 2752, true),
    size("ios-ipad-11", Store::AppStore, "iPad 11-inch display", SizeClass::Tablet, 1668, 2420, false),
    SizeSpec { landscape_only: true, ..size("mac-2880", Store::AppStore, "Mac, 16:10", SizeClass::Wide, 2880, 1800, false) },
    size("play-phone", Store::PlayStore, "Phone, 9:16", SizeClass::Phone, 1080, 1920, true),
    size("play-phone-hd", Store::PlayStore, "Phone, 9:16, high resolution", SizeClass::Phone, 1440, 2560, false),
    size("play-tablet-7", Store::PlayStore, "7-inch tablet, 9:16", SizeClass::Tablet, 1152, 2048, true),
    size("play-tablet-10", Store::PlayStore, "10-inch tablet, 9:16", SizeClass::Tablet, 1620, 2880, true),
    SizeSpec { landscape_only: true, opt_in: true, ..size("play-feature", Store::PlayStore, "Feature graphic", SizeClass::Wide, 1024, 500, true) },
];

/// Looks a size up by id.
pub fn find(id: &str) -> Option<&'static SizeSpec> {
    CATALOG.iter().find(|s| s.id == id)
}

/// The default export set, in catalog order.
pub fn defaults() -> impl Iterator<Item = &'static SizeSpec> {
    CATALOG.iter().filter(|s| s.default)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_unique_and_filename_safe() {
        let mut seen = std::collections::HashSet::new();
        for s in CATALOG {
            assert!(seen.insert(s.id), "duplicate {}", s.id);
            assert!(s.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.'), "{}", s.id);
        }
    }

    #[test]
    fn apple_sizes_are_ones_the_docs_list() {
        let accepted: &[(&str, &[(u32, u32)])] = &[
            ("ios-iphone-6.9", &[(1320, 2868), (1290, 2796), (1260, 2736)]),
            ("ios-iphone-6.5", &[(1284, 2778), (1242, 2688)]),
            ("ios-iphone-6.3", &[(1206, 2622), (1179, 2556)]),
            ("ios-iphone-5.5", &[(1242, 2208)]),
            ("ios-ipad-13", &[(2064, 2752), (2048, 2732)]),
            ("ios-ipad-11", &[(1668, 2420), (1488, 2266), (1640, 2360), (1668, 2388)]),
            ("mac-2880", &[(2880, 1800)]),
        ];
        for (id, ok) in accepted {
            let s = find(id).unwrap();
            assert!(ok.contains(&(s.width, s.height)), "{id}");
            assert_eq!(s.store, Store::AppStore);
        }
    }

    #[test]
    fn required_apple_sizes_are_in_the_default_set() {
        for id in ["ios-iphone-6.9", "ios-ipad-13"] {
            assert!(find(id).unwrap().default, "{id}");
        }
    }

    #[test]
    fn play_phone_sizes_follow_the_documented_limits() {
        for s in CATALOG.iter().filter(|s| s.id.starts_with("play-phone")) {
            let (w, h) = s.dims(false);
            assert!((320..=3840).contains(&w) && (320..=3840).contains(&h), "{}", s.id);
            assert!(f64::from(h) <= 2.3 * f64::from(w), "{}", s.id);
            assert_eq!(w * 16, h * 9, "{} is 9:16", s.id);
            assert!(w >= 1080, "{} meets the 1080 px recommendation", s.id);
        }
    }

    #[test]
    fn play_tablet_sizes_follow_the_documented_limits() {
        for s in CATALOG.iter().filter(|s| s.id.starts_with("play-tablet")) {
            for landscape in [false, true] {
                let (w, h) = s.dims(landscape);
                assert!((1080..=7680).contains(&w) && (1080..=7680).contains(&h), "{}", s.id);
            }
            assert_eq!(s.width * 16, s.height * 9, "{} is 9:16", s.id);
        }
    }

    #[test]
    fn feature_graphic_is_1024_by_500_and_opt_in() {
        let f = find("play-feature").unwrap();
        assert_eq!(f.dims(false), (1024, 500));
        assert_eq!(f.dims(true), (1024, 500));
        assert!(f.opt_in && f.landscape_only);
    }

    #[test]
    fn landscape_swaps_dimensions_where_allowed() {
        let p = find("ios-iphone-6.9").unwrap();
        assert_eq!(p.dims(true), (2868, 1320));
        assert_eq!(find("mac-2880").unwrap().dims(false), (2880, 1800));
    }

    #[test]
    fn default_set_matches_the_documented_list() {
        let ids: Vec<_> = defaults().map(|s| s.id).collect();
        assert_eq!(ids, ["ios-iphone-6.9", "ios-iphone-6.5", "ios-ipad-13", "play-phone", "play-tablet-7", "play-tablet-10", "play-feature"]);
    }

    #[test]
    fn matches_by_id_class_or_store() {
        let s = find("play-phone").unwrap();
        assert!(s.matches("play-phone") && s.matches("phone") && s.matches("play-store"));
        assert!(!s.matches("tablet"));
    }
}
