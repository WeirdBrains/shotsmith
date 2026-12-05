import 'package:jaspr/dom.dart';
import 'package:jaspr/jaspr.dart';

import '../components/layout.dart';
import '../site.dart';

const _platforms = [
  ('Linux x86_64 and aarch64', 'tar.gz, Arch package, .deb, .rpm, Nix', 'Editor and command line'),
  ('Windows x86_64 and arm64', 'zip and installer', 'Editor and command line'),
  ('macOS (Apple Silicon)', 'Shotsmith.app and the command line', 'Editor and command line'),
  ('FreeBSD and OpenBSD', 'tar.gz', 'Command line, and the editor where it builds'),
  ('crates.io', 'cargo install shotsmith-cli', 'Command line'),
];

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
                th([Component.text('Packages')]),
                th([Component.text('Contents')]),
              ]),
            ]),
            tbody([
              for (final (platform, packages, contents) in _platforms)
                tr([
                  td([Component.text(platform)]),
                  td([Component.text(packages)]),
                  td([Component.text(contents)]),
                ]),
            ]),
          ]),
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
              Component.text(': the project format, the editor and every command.'),
            ]),
            li([
              a(href: repoTree('examples/trailmix'), [Component.text('The example project')]),
              Component.text(', or create your own with '),
              code([Component.text('shotsmith new')]),
              Component.text('.'),
            ]),
            li([
              a(href: repoFile('CHANGELOG.md'), [Component.text('The changelog')]),
              Component.text('.'),
            ]),
          ]),
        ]),
      ]),
    ]);
  }
}
