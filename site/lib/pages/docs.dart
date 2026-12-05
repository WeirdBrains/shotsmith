import 'package:jaspr/dom.dart';
import 'package:jaspr/jaspr.dart';

import '../components/layout.dart';
import '../site.dart';

const _guides = [
  ('Project format', 'docs/project-format.md', 'shotsmith.json: the template, screens, assets, units and colours.'),
  ('Editor', 'docs/editor.md', 'The canvas, inspector, screens, undo, saving, themes and export.'),
  ('Command line', 'docs/cli.md', 'Every command and option, exit codes and environment variables.'),
  ('Store sizes', 'docs/store-sizes.md', 'The size catalog, the store rules and where each size was checked.'),
  ('Device frames', 'docs/frames.md', 'Built-in phone, tablet, laptop and window frames, and frame images.'),
  ('Rendering', 'docs/rendering.md', 'Layout, backgrounds, screenshot styling, text, fonts and determinism.'),
  ('Localization', 'docs/localization.md', 'Locales, translator files, right-to-left text and fonts for every script.'),
  ('Export', 'docs/export.md', 'Output folders, the fastlane layout and the store checks.'),
  ('Releases', 'docs/RELEASES.md', 'What each release ships for every platform, signing, and how a release is cut.'),
];

const _commands = [
  ('shotsmith render PROJECT', 'Render every screen at every selected size and locale.', 'shotsmith-render.1'),
  ('shotsmith new DIR', 'Create a project, with sample screenshots unless --empty.', 'shotsmith-new.1'),
  ('shotsmith validate PROJECT', 'Report errors and warnings; --strict for CI.', 'shotsmith-validate.1'),
  ('shotsmith check [DIR]', 'Check rendered images against the store limits.', 'shotsmith-check.1'),
  ('shotsmith sizes', 'Print the size catalog with its sources; --json for scripts.', 'shotsmith-sizes.1'),
  (
    'shotsmith export-text PROJECT',
    'Write every string for translators as CSV, JSON or Apple .strings.',
    'shotsmith-export-text.1',
  ),
  ('shotsmith import-text PROJECT FILE', 'Read translations back into the project.', 'shotsmith-import-text.1'),
  ('shotsmith fonts [PROJECT]', 'List the recommended font packs and what a project needs.', 'shotsmith-fonts.1'),
  (
    'shotsmith add-font PROJECT PACK...',
    'Download font packs with pinned checksums and licenses.',
    'shotsmith-add-font.1',
  ),
  (
    'shotsmith completions SHELL',
    'Print the bash, zsh, fish, elvish or PowerShell completion script.',
    'shotsmith-completions.1',
  ),
  ('shotsmith-editor [PROJECT]', 'Open the desktop editor.', 'shotsmith-editor.1'),
];

const _render = '''<pre><code>shotsmith render my-listing                                   # everything, into out/
shotsmith render my-listing --size ios-iphone-6.9,play-feature --locale de
shotsmith render my-listing --layout fastlane --out fastlane-root
shotsmith render my-listing --dry-run                         # list the files, render nothing
SHOTSMITH_JOBS=2 shotsmith render my-listing --quiet</code></pre>''';

class DocsPage extends StatelessComponent {
  const DocsPage({super.key});

  @override
  Component build(BuildContext context) {
    return Component.fragment([
      pageHero(
        eyebrow: 'Docs',
        title: 'Documentation',
        lede:
            'One guide per feature, kept in the repository next to the code. Start with the project format and the '
            'command line.',
      ),
      div(classes: 'doc wrap', [
        div(classes: 'grid', [
          for (final (title, path, text) in _guides)
            a(href: repoFile(path), classes: 'card link-card', [
              h3([Component.text(title)]),
              p([Component.text(text)]),
            ]),
        ]),
        article(classes: 'prose', [
          h2([Component.text('Commands')]),
          p([
            Component.text('Every command has a man page with each flag ('),
            a(href: repoTree('man'), [Component.text('man/')]),
            Component.text(' in the repository, installed with the packages).'),
          ]),
          table([
            thead([
              tr([
                th([Component.text('Command')]),
                th([Component.text('What it does')]),
                th([Component.text('Manual')]),
              ]),
            ]),
            tbody([
              for (final (cmd, text, man) in _commands)
                tr([
                  td([
                    code([Component.text(cmd)]),
                  ]),
                  td([Component.text(text)]),
                  td([
                    a(href: repoFile('man/$man'), [Component.text(man.replaceAll('.1', '(1)'))]),
                  ]),
                ]),
            ]),
          ]),
          h2([Component.text('Rendering in CI')]),
          p([
            Component.text(
              'Rendered paths go to standard output, one per line, and the summary to standard error; exit status 1 '
              'means the command failed. A typical job:',
            ),
          ]),
          RawText(keepPre(_render)),
          p([
            Component.text('See '),
            a(href: repoFile('docs/export.md'), [Component.text('Export')]),
            Component.text(' for the folder layout and the '),
            a(href: siteLink('/store-sizes'), [Component.text('store sizes')]),
            Component.text(' for every size id.'),
          ]),
          h2([Component.text('Brand')]),
          p([
            Component.text('The logo, icons and colours, with usage notes, are in '),
            a(href: repoFile('BRAND.md'), [Component.text('BRAND.md')]),
            Component.text('.'),
          ]),
        ]),
      ]),
    ]);
  }
}
