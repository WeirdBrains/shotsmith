//! The recommended font packs: pinned files with their sizes and SHA-256 sums, and the license of each.
//! Every URL names a commit, so the bytes never change; a download that does not match is rejected.

use crate::fonts::{File, License, Pack};
use crate::scripts::Script;

/// Every recommended pack, in the order `shotsmith fonts` lists them.
pub const PACKS: &[Pack] = &[
    Pack {
        id: "arabic",
        label: "Noto Sans Arabic",
        family: "Noto Sans Arabic",
        scripts: &[Script::Arabic],
        files: &[
            File {
                name: "NotoSansArabic-Regular.ttf",
                url: "https://raw.githubusercontent.com/notofonts/notofonts.github.io/1849072fd17c2f59a818adde39331cddbbf77bec/fonts/NotoSansArabic/hinted/ttf/NotoSansArabic-Regular.ttf",
                sha256: "bdff3e5659d67e67def05b33f749683b9376ae819d65d3dd62ac4640b3aaef48",
                bytes: 234892,
            },
            File {
                name: "NotoSansArabic-Bold.ttf",
                url: "https://raw.githubusercontent.com/notofonts/notofonts.github.io/1849072fd17c2f59a818adde39331cddbbf77bec/fonts/NotoSansArabic/hinted/ttf/NotoSansArabic-Bold.ttf",
                sha256: "4e5462d2e8be880317b9f49b5b2da109ddb6a3563d91cc604b67f3535832a555",
                bytes: 261460,
            },
        ],
        copyright: "Copyright 2022 The Noto Project Authors (https://github.com/notofonts/arabic)",
        license: License {
            name: "SIL Open Font License 1.1",
            file: "NotoSansArabic-OFL.txt",
            url: "https://raw.githubusercontent.com/notofonts/arabic/f1ba474be91d6a5d2cfcc4374bb03cc5f1011088/OFL.txt",
            sha256: "a7a5a25eb188bf1cd96982030d53e23c33485c69b1044a562254226857ee13af",
            bytes: 4382,
        },
        source: "https://github.com/notofonts/arabic",
    },
    Pack {
        id: "hebrew",
        label: "Noto Sans Hebrew",
        family: "Noto Sans Hebrew",
        scripts: &[Script::Hebrew],
        files: &[
            File {
                name: "NotoSansHebrew-Regular.ttf",
                url: "https://raw.githubusercontent.com/notofonts/notofonts.github.io/1849072fd17c2f59a818adde39331cddbbf77bec/fonts/NotoSansHebrew/hinted/ttf/NotoSansHebrew-Regular.ttf",
                sha256: "cdefaf8efd47045f6820928eba84db5bed7557539328952b5f828315485e02ee",
                bytes: 26860,
            },
            File {
                name: "NotoSansHebrew-Bold.ttf",
                url: "https://raw.githubusercontent.com/notofonts/notofonts.github.io/1849072fd17c2f59a818adde39331cddbbf77bec/fonts/NotoSansHebrew/hinted/ttf/NotoSansHebrew-Bold.ttf",
                sha256: "da9226e886c245a7e11673c24dec82bded64d8574c1e1f03983bf89297d2aaa8",
                bytes: 26860,
            },
        ],
        copyright: "Copyright 2022 The Noto Project Authors (https://github.com/notofonts/hebrew)",
        license: License {
            name: "SIL Open Font License 1.1",
            file: "NotoSansHebrew-OFL.txt",
            url: "https://raw.githubusercontent.com/notofonts/hebrew/3d639736161377dd9acf51441dd17e44daea0da4/OFL.txt",
            sha256: "e08036dbb38d9e7a033a721e0ca60befde2ed9d1a8075922dbd3429093dd793b",
            bytes: 4382,
        },
        source: "https://github.com/notofonts/hebrew",
    },
    Pack {
        id: "devanagari",
        label: "Noto Sans Devanagari",
        family: "Noto Sans Devanagari",
        scripts: &[Script::Devanagari],
        files: &[
            File {
                name: "NotoSansDevanagari-Regular.ttf",
                url: "https://raw.githubusercontent.com/notofonts/notofonts.github.io/1849072fd17c2f59a818adde39331cddbbf77bec/fonts/NotoSansDevanagari/hinted/ttf/NotoSansDevanagari-Regular.ttf",
                sha256: "4e3c66638958c3e2ab5d37f47a8deb89fffeb7be9985c665a519bbc7ba762313",
                bytes: 243520,
            },
            File {
                name: "NotoSansDevanagari-Bold.ttf",
                url: "https://raw.githubusercontent.com/notofonts/notofonts.github.io/1849072fd17c2f59a818adde39331cddbbf77bec/fonts/NotoSansDevanagari/hinted/ttf/NotoSansDevanagari-Bold.ttf",
                sha256: "6a09c8d797cfc803d32cdc731e809424d74cbaff59f503de34ade421a08e5bc2",
                bytes: 250176,
            },
        ],
        copyright: "Copyright 2022 The Noto Project Authors (https://github.com/notofonts/devanagari)",
        license: License {
            name: "SIL Open Font License 1.1",
            file: "NotoSansDevanagari-OFL.txt",
            url: "https://raw.githubusercontent.com/notofonts/devanagari/7810f785f3e530048852cd14c226e8b3d3b4654f/OFL.txt",
            sha256: "a216f6f8d85c7228093e0ee5e258d9d377e6671f68acb4db1930b29583d0f331",
            bytes: 4386,
        },
        source: "https://github.com/notofonts/devanagari",
    },
    Pack {
        id: "bengali",
        label: "Noto Sans Bengali",
        family: "Noto Sans Bengali",
        scripts: &[Script::Bengali],
        files: &[
            File {
                name: "NotoSansBengali-Regular.ttf",
                url: "https://raw.githubusercontent.com/notofonts/notofonts.github.io/1849072fd17c2f59a818adde39331cddbbf77bec/fonts/NotoSansBengali/hinted/ttf/NotoSansBengali-Regular.ttf",
                sha256: "b55c62ee531e3214da6c0701daecea89a52ba42db7d8206b92e6b51f397a3193",
                bytes: 143072,
            },
            File {
                name: "NotoSansBengali-Bold.ttf",
                url: "https://raw.githubusercontent.com/notofonts/notofonts.github.io/1849072fd17c2f59a818adde39331cddbbf77bec/fonts/NotoSansBengali/hinted/ttf/NotoSansBengali-Bold.ttf",
                sha256: "923c6a4c2eb618a57ed83f4bca855b4f5287b87906a4d9df40a2ffa8ebd8c2e8",
                bytes: 144828,
            },
        ],
        copyright: "Copyright 2022 The Noto Project Authors (https://github.com/notofonts/bengali)",
        license: License {
            name: "SIL Open Font License 1.1",
            file: "NotoSansBengali-OFL.txt",
            url: "https://raw.githubusercontent.com/notofonts/bengali/77700fdcbc4914c41040e61ba294218a6c762451/OFL.txt",
            sha256: "754f0e221aa7d5a915489f3bf1f20fe53ddc35ab2834a4d91656d78f9622de70",
            bytes: 4383,
        },
        source: "https://github.com/notofonts/bengali",
    },
    Pack {
        id: "tamil",
        label: "Noto Sans Tamil",
        family: "Noto Sans Tamil",
        scripts: &[Script::Tamil],
        files: &[
            File {
                name: "NotoSansTamil-Regular.ttf",
                url: "https://raw.githubusercontent.com/notofonts/notofonts.github.io/1849072fd17c2f59a818adde39331cddbbf77bec/fonts/NotoSansTamil/hinted/ttf/NotoSansTamil-Regular.ttf",
                sha256: "3c0a186feb3c63c7f6d63e1511dcdc144e745ae09b98e217c83f3e317974f6f9",
                bytes: 73992,
            },
            File {
                name: "NotoSansTamil-Bold.ttf",
                url: "https://raw.githubusercontent.com/notofonts/notofonts.github.io/1849072fd17c2f59a818adde39331cddbbf77bec/fonts/NotoSansTamil/hinted/ttf/NotoSansTamil-Bold.ttf",
                sha256: "683682d585698b8b44da066d4903762d8aaa471bdffb919ac869753689ba3950",
                bytes: 77176,
            },
        ],
        copyright: "Copyright 2022 The Noto Project Authors (https://github.com/notofonts/tamil)",
        license: License {
            name: "SIL Open Font License 1.1",
            file: "NotoSansTamil-OFL.txt",
            url: "https://raw.githubusercontent.com/notofonts/tamil/d2a920062c15d45dfa7449eec4ea6e6d731f8ab9/OFL.txt",
            sha256: "f8ff8ce7d0a81bf8d5e121c635ef027250c531f2fd37d5988b8dd6e45f19d7f1",
            bytes: 4381,
        },
        source: "https://github.com/notofonts/tamil",
    },
    Pack {
        id: "thai",
        label: "Noto Sans Thai",
        family: "Noto Sans Thai",
        scripts: &[Script::Thai],
        files: &[
            File {
                name: "NotoSansThai-Regular.ttf",
                url: "https://raw.githubusercontent.com/notofonts/notofonts.github.io/1849072fd17c2f59a818adde39331cddbbf77bec/fonts/NotoSansThai/hinted/ttf/NotoSansThai-Regular.ttf",
                sha256: "61cf814eec46b294d6ea4401ac295d0cecd5207bd2331dcc5a15e7301d30ee44",
                bytes: 37780,
            },
            File {
                name: "NotoSansThai-Bold.ttf",
                url: "https://raw.githubusercontent.com/notofonts/notofonts.github.io/1849072fd17c2f59a818adde39331cddbbf77bec/fonts/NotoSansThai/hinted/ttf/NotoSansThai-Bold.ttf",
                sha256: "2ac6c6e8a478e23b15f76e4894af1fa2210f8f350e4e6e54aad530bec03efbfb",
                bytes: 37824,
            },
        ],
        copyright: "Copyright 2022 The Noto Project Authors (https://github.com/notofonts/thai)",
        license: License {
            name: "SIL Open Font License 1.1",
            file: "NotoSansThai-OFL.txt",
            url: "https://raw.githubusercontent.com/notofonts/thai/9ef4bbfd97e2187b5e526d123c04a0a35b91333d/OFL.txt",
            sha256: "dad6e6abc2bf3fc37cc698af7607c3f4d4235039695713b222e5a034fb5b9b1c",
            bytes: 4380,
        },
        source: "https://github.com/notofonts/thai",
    },
    Pack {
        id: "jp",
        label: "Noto Sans JP (Japanese)",
        family: "Noto Sans JP",
        scripts: &[Script::Kana, Script::Han],
        files: &[
            File {
                name: "NotoSansJP-Regular.otf",
                url: "https://raw.githubusercontent.com/notofonts/noto-cjk/f8d157532fbfaeda587e826d4cd5b21a49186f7c/Sans/SubsetOTF/JP/NotoSansJP-Regular.otf",
                sha256: "dff723ba59d57d136764a04b9b2d03205544f7cd785a711442d6d2d085ac5073",
                bytes: 4533028,
            },
            File {
                name: "NotoSansJP-Bold.otf",
                url: "https://raw.githubusercontent.com/notofonts/noto-cjk/f8d157532fbfaeda587e826d4cd5b21a49186f7c/Sans/SubsetOTF/JP/NotoSansJP-Bold.otf",
                sha256: "1b0edfb500b73a4fa8a4fcaae1bbbd403994e08e73e3e0da37e70d3853f42c5f",
                bytes: 4656448,
            },
        ],
        copyright: "Copyright 2014-2021 Adobe (http://www.adobe.com/)",
        license: License {
            name: "SIL Open Font License 1.1",
            file: "NotoSansCJK-OFL.txt",
            url: "https://raw.githubusercontent.com/notofonts/noto-cjk/f8d157532fbfaeda587e826d4cd5b21a49186f7c/Sans/LICENSE",
            sha256: "6a73f9541c2de74158c0e7cf6b0a58ef774f5a780bf191f2d7ec9cc53efe2bf2",
            bytes: 4301,
        },
        source: "https://github.com/notofonts/noto-cjk",
    },
    Pack {
        id: "kr",
        label: "Noto Sans KR (Korean)",
        family: "Noto Sans KR",
        scripts: &[Script::Hangul],
        files: &[
            File {
                name: "NotoSansKR-Regular.otf",
                url: "https://raw.githubusercontent.com/notofonts/noto-cjk/f8d157532fbfaeda587e826d4cd5b21a49186f7c/Sans/SubsetOTF/KR/NotoSansKR-Regular.otf",
                sha256: "69975a0ac8472717870aefeab0a4d52739308d90856b9955313b2ad5e0148d68",
                bytes: 4644748,
            },
            File {
                name: "NotoSansKR-Bold.otf",
                url: "https://raw.githubusercontent.com/notofonts/noto-cjk/f8d157532fbfaeda587e826d4cd5b21a49186f7c/Sans/SubsetOTF/KR/NotoSansKR-Bold.otf",
                sha256: "5a6ceb287ed2fc6cfc6213144ebea68cbd94b20fc9eb873d8486493bf02d9bda",
                bytes: 4816044,
            },
        ],
        copyright: "Copyright 2014-2021 Adobe (http://www.adobe.com/)",
        license: License {
            name: "SIL Open Font License 1.1",
            file: "NotoSansCJK-OFL.txt",
            url: "https://raw.githubusercontent.com/notofonts/noto-cjk/f8d157532fbfaeda587e826d4cd5b21a49186f7c/Sans/LICENSE",
            sha256: "6a73f9541c2de74158c0e7cf6b0a58ef774f5a780bf191f2d7ec9cc53efe2bf2",
            bytes: 4301,
        },
        source: "https://github.com/notofonts/noto-cjk",
    },
    Pack {
        id: "sc",
        label: "Noto Sans SC (Simplified Chinese)",
        family: "Noto Sans SC",
        scripts: &[Script::Han],
        files: &[
            File {
                name: "NotoSansSC-Regular.otf",
                url: "https://raw.githubusercontent.com/notofonts/noto-cjk/f8d157532fbfaeda587e826d4cd5b21a49186f7c/Sans/SubsetOTF/SC/NotoSansSC-Regular.otf",
                sha256: "faa6c9df652116dde789d351359f3d7e5d2285a2b2a1f04a2d7244df706d5ea9",
                bytes: 8331336,
            },
            File {
                name: "NotoSansSC-Bold.otf",
                url: "https://raw.githubusercontent.com/notofonts/noto-cjk/f8d157532fbfaeda587e826d4cd5b21a49186f7c/Sans/SubsetOTF/SC/NotoSansSC-Bold.otf",
                sha256: "c6cb5a93abaa9edc8ee7463b7ebb7f42d618d40e6ed2f7a5371c97b0b64767c0",
                bytes: 8543168,
            },
        ],
        copyright: "Copyright 2014-2021 Adobe (http://www.adobe.com/)",
        license: License {
            name: "SIL Open Font License 1.1",
            file: "NotoSansCJK-OFL.txt",
            url: "https://raw.githubusercontent.com/notofonts/noto-cjk/f8d157532fbfaeda587e826d4cd5b21a49186f7c/Sans/LICENSE",
            sha256: "6a73f9541c2de74158c0e7cf6b0a58ef774f5a780bf191f2d7ec9cc53efe2bf2",
            bytes: 4301,
        },
        source: "https://github.com/notofonts/noto-cjk",
    },
    Pack {
        id: "tc",
        label: "Noto Sans TC (Traditional Chinese)",
        family: "Noto Sans TC",
        scripts: &[Script::Han],
        files: &[
            File {
                name: "NotoSansTC-Regular.otf",
                url: "https://raw.githubusercontent.com/notofonts/noto-cjk/f8d157532fbfaeda587e826d4cd5b21a49186f7c/Sans/SubsetOTF/TC/NotoSansTC-Regular.otf",
                sha256: "5bab0cb3c1cf89dde07c4a95a4054b195afbcfe784d69d75c340780712237537",
                bytes: 5683368,
            },
            File {
                name: "NotoSansTC-Bold.otf",
                url: "https://raw.githubusercontent.com/notofonts/noto-cjk/f8d157532fbfaeda587e826d4cd5b21a49186f7c/Sans/SubsetOTF/TC/NotoSansTC-Bold.otf",
                sha256: "55420b259eb119bf5f2a0aadba10cf9d736c12d64ab93e78546d69ef5f43558b",
                bytes: 5839972,
            },
        ],
        copyright: "Copyright 2014-2021 Adobe (http://www.adobe.com/)",
        license: License {
            name: "SIL Open Font License 1.1",
            file: "NotoSansCJK-OFL.txt",
            url: "https://raw.githubusercontent.com/notofonts/noto-cjk/f8d157532fbfaeda587e826d4cd5b21a49186f7c/Sans/LICENSE",
            sha256: "6a73f9541c2de74158c0e7cf6b0a58ef774f5a780bf191f2d7ec9cc53efe2bf2",
            bytes: 4301,
        },
        source: "https://github.com/notofonts/noto-cjk",
    },
];
