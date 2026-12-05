import 'package:jaspr/dom.dart';
import 'package:jaspr/jaspr.dart';

import '../components/layout.dart';
import '../site.dart';

/// Label and file for one download link.
typedef _Link = (String, String);

List<_Link> _linux(String arch, String triple, String deb, String rpm) => [
  ('tar.gz', releaseArchive(triple, 'tar.gz')),
  ('zip', releaseArchive(triple, 'zip')),
  ('.deb', releaseFile('shotsmith_$latestVersion-1_$deb.deb')),
  ('.rpm', releaseFile('shotsmith-$latestVersion-1.$rpm.rpm')),
  ('Arch', releaseFile('shotsmith-$latestVersion-1-$arch.pkg.tar.zst')),
];

final _platforms = <(String, String, List<_Link>)>[
  (
    'Linux x86_64',
    'Editor and command line',
    _linux('x86_64', 'x86_64-unknown-linux-gnu', 'amd64', 'x86_64'),
  ),
  (
    'Linux aarch64',
    'Editor and command line',
    _linux('aarch64', 'aarch64-unknown-linux-gnu', 'arm64', 'aarch64'),
  ),
  (
    'Windows x86_64',
    'Editor and command line',
    [
      ('installer', releaseArchive('x86_64-pc-windows-msvc-setup', 'exe')),
      ('msi', releaseArchive('x86_64-pc-windows-msvc', 'msi')),
      ('zip', releaseArchive('x86_64-pc-windows-msvc', 'zip')),
    ],
  ),
  (
    'Windows arm64',
    'Editor and command line',
    [
      ('installer', releaseArchive('aarch64-pc-windows-msvc-setup', 'exe')),
      ('msi', releaseArchive('aarch64-pc-windows-msvc', 'msi')),
      ('zip', releaseArchive('aarch64-pc-windows-msvc', 'zip')),
    ],
  ),
  (
    'macOS (Apple Silicon)',
    'Shotsmith.app and the command line',
    [
      ('dmg', releaseArchive('aarch64-apple-darwin', 'dmg')),
      ('zip', releaseArchive('aarch64-apple-darwin', 'zip')),
      ('tar.gz', releaseArchive('aarch64-apple-darwin', 'tar.gz')),
    ],
  ),
  (
    'FreeBSD x86_64 and aarch64',
    'Command line (the editor on x86_64)',
    [
      ('x86_64 pkg', releaseArchive('x86_64-unknown-freebsd', 'pkg')),
      ('x86_64 tar.gz', releaseArchive('x86_64-unknown-freebsd', 'tar.gz')),
      ('aarch64 pkg', releaseArchive('aarch64-unknown-freebsd', 'pkg')),
      ('aarch64 tar.gz', releaseArchive('aarch64-unknown-freebsd', 'tar.gz')),
    ],
  ),
  (
    'OpenBSD x86_64 and aarch64',
    'Command line',
    [
      ('x86_64 tar.gz', releaseArchive('x86_64-unknown-openbsd', 'tar.gz')),
      ('aarch64 tar.gz', releaseArchive('aarch64-unknown-openbsd', 'tar.gz')),
    ],
  ),
];

const _taur =
    '''<pre><code>yay --aururl https://pkg.taur.weirdbrains.com --aurrpcurl 'https://pkg.taur.weirdbrains.com/rpc?' -S shotsmith-bin</code></pre>''';

const _nix = '''<pre><code>nix run github:WeirdBrains/shotsmith               # the command line
nix run github:WeirdBrains/shotsmith#editor        # the editor
nix profile install github:WeirdBrains/shotsmith</code></pre>''';

const _crates = '''<pre><code>cargo install --locked shotsmith-cli       # shotsmith
cargo install --locked shotsmith-editor    # shotsmith-editor</code></pre>''';

const _source = '''<pre><code># Rust 1.99 or newer
cargo install --locked --git https://github.com/WeirdBrains/shotsmith shotsmith-cli      # shotsmith
cargo install --locked --git https://github.com/WeirdBrains/shotsmith shotsmith-editor   # shotsmith-editor</code></pre>''';

const _checkout = '''<pre><code>git clone https://github.com/WeirdBrains/shotsmith
cd shotsmith
cargo build --release          # target/release/shotsmith and target/release/shotsmith-editor
./target/release/shotsmith new my-listing</code></pre>''';

class DownloadPage extends StatelessComponent {
  const DownloadPage({super.key});

  @override
  Component build(BuildContext context) {
    return Component.fragment([
      pageHero(
        eyebrow: 'Download',
        title: 'Get Shotsmith',
        lede:
            'Two programs: shotsmith-editor, the desktop editor, and shotsmith, the command line for scripts and CI. '
            'Both read the same project files and render identical images.',
      ),
      div(classes: 'doc wrap', [
        article(classes: 'prose', [
          h2([Component.text('Release packages')]),
          p([
            Component.text('Release builds are published on the '),
            a(href: releasesUrl, [Component.text('GitHub releases page')]),
            Component.text(
              '. Every package includes the man pages and shell completions; the Linux packages add the desktop '
              'entry and icons.',
            ),
          ]),
          table(classes: 'downloads', [
            thead([
              tr([
                th([Component.text('Platform')]),
                th([Component.text('Download')]),
                th([Component.text('Contents')]),
              ]),
            ]),
            tbody([
              for (final (platform, contents, links) in _platforms)
                tr([
                  td([Component.text(platform)]),
                  td([
                    for (var i = 0; i < links.length; i++) ...[
                      if (i > 0) Component.text(' · '),
                      a(href: links[i].$2, [Component.text(links[i].$1)]),
                    ],
                  ]),
                  td([Component.text(contents)]),
                ]),
            ]),
          ]),
          p([
            Component.text('Version $latestVersion. Checksums are in '),
            a(href: releaseFile('SHA256SUMS'), [Component.text('SHA256SUMS')]),
            Component.text(
              '. The Linux zip, tar.gz, deb, rpm and Arch files are for the editor and command line; '
              'the ',
            ),
            code([Component.text('shotsmith-standalone')]),
            Component.text(
              ' packages (same file names with "-standalone") ship the command line without the editor '
              'or its libraries.',
            ),
          ]),
          h2([Component.text('Arch Linux (TAUR)')]),
          RawText(keepPre(_taur)),
          h2([Component.text('Nix')]),
          RawText(keepPre(_nix)),
          h2([Component.text('From crates.io')]),
          RawText(keepPre(_crates)),
          h2([Component.text('Install from source')]),
          p([
            Component.text('With a Rust toolchain from '),
            a(href: 'https://rustup.rs', [Component.text('rustup')]),
            Component.text(', install either program straight from the repository:'),
          ]),
          RawText(keepPre(_source)),
          p([Component.text('Or build both from a checkout:')]),
          RawText(keepPre(_checkout)),
          p([
            Component.text(
              'On Linux the editor needs a Wayland or X11 session and OpenGL; the command line needs nothing but '
              'itself. Neither reads system fonts, so output does not depend on what is installed.',
            ),
          ]),
          h2([Component.text('Next')]),
          ul([
            li([
              a(href: siteLink('/docs'), [Component.text('The docs')]),
              Component.text(
                ': the project format, the editor and every command.',
              ),
            ]),
            li([
              a(href: repoTree('examples/trailmix'), [
                Component.text('The example project'),
              ]),
              Component.text(', or create your own with '),
              code([Component.text('shotsmith new')]),
              Component.text('.'),
            ]),
            li([
              a(href: repoFile('CHANGELOG.md'), [
                Component.text('The changelog'),
              ]),
              Component.text('.'),
            ]),
          ]),
        ]),
      ]),
    ]);
  }
}
