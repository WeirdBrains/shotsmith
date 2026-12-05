# Store sizes

Shotsmith's size catalog (`shotsmith sizes`) was checked on 2026-12-05 against the stores' own
documentation:

- Apple: [Screenshot specifications](https://developer.apple.com/help/app-store-connect/reference/app-information/screenshot-specifications/)
  (App Store Connect Help).
- Google: [Add preview assets to showcase your app](https://support.google.com/googleplay/android-developer/answer/9866151)
  (Play Console Help).

## Rules the stores state

Apple

- At least 1 and up to 10 screenshots per device size; `.jpeg`, `.jpg` or `.png`.
- Images cannot include alpha channels or transparency.
- Required: one iPhone size (the 6.9" class, or the 6.5" class if you do not provide 6.9") and, if the
  app runs on iPad, the 13" iPad size. App Store Connect scales the highest required size down for
  smaller devices when the UI is the same.
- 6.9" display class accepts 1320 x 2868, 1290 x 2796 or 1260 x 2736 (portrait; swap for landscape).
- 6.5" display class accepts 1284 x 2778 or 1242 x 2688.
- 6.3" class: 1206 x 2622 or 1179 x 2556. 5.5" class: 1242 x 2208.
- iPad 13": 2064 x 2752 or 2048 x 2732. iPad 11": 1668 x 2420 (among several accepted).
- Mac: one of 1280 x 800, 1440 x 900, 2560 x 1600 or 2880 x 1800 (16:10).

Google Play

- Screenshots: 2 to 8 per device type, PNG or JPEG, up to 8 MB each, no alpha (24-bit PNG), each side
  between 320 px and 3,840 px for phones, and the long side at most 2.3 times the short side.
- Large screens (tablets, Chromebooks): at least 4 screenshots, each side between 1,080 px and 7,680 px,
  16:9 landscape or 9:16 portrait.
- To be eligible for recommendation surfaces, apps need at least four 9:16 or 16:9 screenshots of at
  least 1080 px.
- Feature graphic: exactly 1024 x 500 px, JPEG or 24-bit PNG (no alpha).
- Google asks that screenshots show the app interface and not include extra text, graphics or device
  frames for some device types (watch, TV, Wear); phone and tablet listings commonly use stylized
  images, which Google allows ("Stylized screenshots that break UI across multiple uploaded images
  are allowed, but prioritize UI in the first three screenshots").

## The catalog

| id | store | device | pixels (portrait) |
|---|---|---|---|
| `ios-iphone-6.9` | App Store | iPhone, 6.9" class | 1320 x 2868 |
| `ios-iphone-6.5` | App Store | iPhone, 6.5" class | 1284 x 2778 |
| `ios-iphone-6.3` | App Store | iPhone, 6.3" class | 1206 x 2622 |
| `ios-iphone-5.5` | App Store | iPhone, 5.5" class | 1242 x 2208 |
| `ios-ipad-13` | App Store | iPad, 13" | 2064 x 2752 |
| `ios-ipad-11` | App Store | iPad, 11" | 1668 x 2420 |
| `mac-2880` | App Store | Mac (landscape only) | 2880 x 1800 |
| `play-phone` | Google Play | phone, 9:16 | 1080 x 1920 |
| `play-phone-hd` | Google Play | phone, 9:16 | 1440 x 2560 |
| `play-tablet-7` | Google Play | 7" tablet, 9:16 | 1152 x 2048 |
| `play-tablet-10` | Google Play | 10" tablet, 9:16 | 1620 x 2880 |
| `play-feature` | Google Play | feature graphic (landscape only) | 1024 x 500 |

Default export set: `ios-iphone-6.9`, `ios-iphone-6.5`, `ios-ipad-13`, `play-phone`, `play-tablet-7`,
`play-tablet-10`, `play-feature`.

Notes

- Google no longer distinguishes 7" and 10" tablets by pixel size; both use 9:16 or 16:9 inside the
  1,080 to 7,680 px range. The two catalog entries are conventional small and large choices that pass
  those rules.
- Landscape swaps width and height (`--landscape`). `mac-2880` and `play-feature` are landscape only
  and ignore the flag.
- Every image Shotsmith writes is an opaque RGB PNG, which satisfies both stores' no-alpha rules.

The limits `shotsmith check` enforces are listed in [Export](export.md#store-limits). Apple takes only the
pixel sizes it lists for each display class (`apple_accepted` in `crates/shotsmith-core/src/store.rs`);
update that table with the catalog.

## Updating the catalog

Sizes live in `crates/shotsmith-core/src/sizes.rs`. Change that file and this page together, update the
verification date above, and run the tests: they check each size against the stores' stated limits.
