import 'package:jaspr/dom.dart';
import 'package:jaspr/jaspr.dart';

import '../components/shots.dart';
import '../site.dart';

Component _card(String title, String text) => div(classes: 'card', [
  h3([Component.text(title)]),
  p([Component.text(text)]),
]);

const _quickStart = '''<pre><code>shotsmith new my-listing                      # a project with sample screenshots
shotsmith render my-listing --out out         # every screen, size and locale
shotsmith render my-listing --layout fastlane --out my-app   # folders for deliver and supply
shotsmith check out                           # store limits: sizes, alpha, file size, counts
shotsmith-editor my-listing                   # or design it in the editor</code></pre>''';

class Home extends StatelessComponent {
  const Home({super.key});

  @override
  Component build(BuildContext context) {
    return Component.fragment([
      section(classes: 'hero wrap', [
        img(src: siteLink('images/shotsmith-mark.svg'), alt: '', classes: 'hero-mark'),
        span(classes: 'eyebrow', [Component.text('Desktop editor · Command line · Open source')]),
        h1([Component.text('Store screenshots, framed and localized')]),
        p(classes: 'lede', [
          Component.text(
            'Shotsmith turns raw app screenshots into finished App Store and Google Play listing images: '
            'backgrounds, device frames, shadows and headlines, rendered at every store size and in every '
            'language from one project. Design in the editor, render in CI with the same engine.',
          ),
        ]),
        div(classes: 'actions', [
          a(href: siteLink('/download'), classes: 'button solid', [Component.text('Get Shotsmith')]),
          a(href: siteLink('/docs'), classes: 'button', [Component.text('Read the docs')]),
          a(href: repoUrl, classes: 'button', [Component.text('Source on GitHub')]),
        ]),
      ]),
      section(classes: 'section band', [
        div(classes: 'wrap', [
          div(classes: 'section-head', [
            h2([Component.text('What it makes')]),
            p([
              Component.text('Rendered by '),
              code([Component.text('shotsmith render')]),
              Component.text(' from the '),
              a(href: repoTree('examples/trailmix'), [Component.text('example project')]),
              Component.text(
                ' in the repository: four screens, English and German, every size. '
                'Nothing here was touched up afterwards.',
              ),
            ]),
          ]),
          div(classes: 'gallery', [
            shot(
              'gallery/iphone-set.png',
              'Four iPhone 6.9-inch App Store screenshots with gradient backgrounds, device frames and headlines',
              'App Store, iPhone 6.9": one shared template, four screens, an accent word and a badge.',
              classes: 'wide',
            ),
            shot(
              'gallery/iphone-set-de.png',
              'The same four screenshots with German headlines and a German badge',
              'The same project in German: translated text, the same layout.',
              classes: 'wide',
            ),
            shot(
              'gallery/ipad.png',
              'An iPad 13-inch screenshot with a tablet frame',
              'iPad 13" with the built-in tablet frame.',
            ),
            shot(
              'gallery/play-feature.png',
              'A Google Play feature graphic, 1024 by 500 pixels',
              'The Google Play feature graphic, 1024 x 500.',
            ),
          ]),
        ]),
      ]),
      section(classes: 'section', [
        div(classes: 'wrap', [
          div(classes: 'section-head', [
            h2([Component.text('The editor')]),
            p([
              Component.text(
                'The preview is drawn by the same renderer that exports, so what you see is the exported pixel. '
                'Drag, resize and tilt the screenshot and text, edit every property, add screens by dropping '
                'screenshots on the window, undo anything. Screenshots of the editor on Linux, in a virtual display.',
              ),
            ]),
          ]),
          div(classes: 'shots', [
            shot(
              'editor/editor-dark.png',
              'The Shotsmith editor with the example project open: layers, canvas, inspector and screen thumbnails',
              'Layers on the left, the canvas, the inspector on the right and every screen below.',
              classes: 'wide',
            ),
            shot(
              'editor/editor-translations.png',
              'The Translations window listing every headline and subtitle by locale',
              'Every string by locale, with CSV, JSON and Apple .strings export and import for translators.',
            ),
            shot(
              'editor/editor-export.png',
              'The Export window with sizes, locales and the fastlane layout option',
              'Export every size and locale, optionally in the fastlane layout, with store checks after.',
            ),
            shot(
              'editor/editor-light.png',
              'The editor in its light theme',
              'A light theme is one menu away.',
              classes: 'wide',
            ),
          ]),
        ]),
      ]),
      section(classes: 'section band', [
        div(classes: 'wrap', [
          div(classes: 'section-head', [
            h2([Component.text('Everything a listing needs')]),
          ]),
          div(classes: 'grid', [
            _card(
              'Every store size',
              'App Store iPhone, iPad and Mac sizes and Google Play phone, tablet and feature graphic sizes, '
                  'each checked against the stores\' own documentation. One project renders all of them.',
            ),
            _card(
              'Device frames',
              'Generic phone, classic phone, tablet, laptop and desktop window frames drawn as vectors, with your '
                  'colours and bezel. Or bring a frame image; Shotsmith finds its screen.',
            ),
            _card(
              'Backgrounds and layouts',
              'Solid colours, linear and radial gradients and images; panoramas that run across screens; hero '
                  'groups of up to three screenshots overlapping, fanned or in a row; tilt and shadows.',
            ),
            _card(
              'Text that fits',
              'Headlines and subtitles with strong, accent and big spans, badges and callouts, automatic text '
                  'colour for contrast, scrims, and auto-shrink when a translation runs long.',
            ),
            _card(
              'Localization',
              'Text, screenshots and nudges per locale; CSV, JSON and .strings for translators; right-to-left mirroring; '
                  'Noto fonts for Arabic, Hebrew, Indic, Thai and CJK scripts on request.',
            ),
            _card(
              'fastlane and store checks',
              'Write the folders fastlane deliver and supply upload from, then check every image against the '
                  'store limits: sizes, alpha, file size and screenshot counts.',
            ),
            _card(
              'The same pixels everywhere',
              'Rendering never reads system fonts, the clock or randomness. The bundled Inter and your project\'s '
                  'fonts only, so a render on a laptop matches the one in CI.',
            ),
            _card(
              'Open source',
              'A native Rust desktop app and command line for Linux, macOS, Windows and the BSDs. BSD-3-Clause.',
            ),
          ]),
        ]),
      ]),
      section(classes: 'section', [
        div(classes: 'wrap', [
          div(classes: 'section-head', [
            h2([Component.text('From the command line')]),
            p([
              Component.text('The editor and the '),
              code([Component.text('shotsmith')]),
              Component.text(' command share one project file and one renderer. '),
              a(href: siteLink('/docs'), [Component.text('All commands')]),
              Component.text('.'),
            ]),
          ]),
          div(classes: 'prose', [RawText(_quickStart.replaceAll('\n', '&#10;'))]),
          div(classes: 'actions left', [
            a(href: siteLink('/download'), classes: 'button solid', [Component.text('Install')]),
            a(href: siteLink('/store-sizes'), classes: 'button', [Component.text('Store sizes')]),
          ]),
        ]),
      ]),
    ]);
  }
}
