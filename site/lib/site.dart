/// Public URLs and copy used across the Shotsmith site.
library;

/// Where the site is served: the custom domain at its root. For a github.io project page build with
/// `--dart-define=SITE_BASE=/shotsmith/ --dart-define=SITE_URL=https://weirdbrains.github.io/shotsmith`.
const siteBase = String.fromEnvironment('SITE_BASE', defaultValue: '/');
const siteUrl = String.fromEnvironment('SITE_URL', defaultValue: 'https://shotsmith.weirdbrains.com');

/// A site-internal link that works under [siteBase].
String siteLink(String path) => '$siteBase${path.startsWith('/') ? path.substring(1) : path}';

const siteTitle = 'Shotsmith';
const siteTagline = 'Store screenshots, framed and localized';
const siteDescription =
    'Shotsmith turns raw app screenshots into finished App Store and Google Play listing images: backgrounds, '
    'device frames, headlines, every store size and every language from one project. A native desktop editor and '
    'command line, open source under BSD-3-Clause.';

const repoUrl = 'https://github.com/WeirdBrains/shotsmith';
const releasesUrl = '$repoUrl/releases';
const mainSiteUrl = 'https://weirdbrains.com';
const orgUrl = 'https://github.com/WeirdBrains';
const taurUrl = 'https://pkg.taur.weirdbrains.com';

/// A file in the repository on GitHub (docs, examples, man pages).
String repoFile(String path) => '$repoUrl/blob/main/$path';

/// A folder in the repository on GitHub.
String repoTree(String path) => '$repoUrl/tree/main/$path';

/// The current release. Update with each release (docs/RELEASES.md step 7); the links on the download page are
/// built from it and from the file names `scripts/dist-*.sh` write.
const latestVersion = '0.1.0';

/// A file attached to the latest GitHub release.
String releaseFile(String name) => '$repoUrl/releases/download/v$latestVersion/$name';

/// The latest release's file for a target triple, with its extension.
String releaseArchive(String triple, String ext) => releaseFile('shotsmith-$latestVersion-$triple.$ext');
