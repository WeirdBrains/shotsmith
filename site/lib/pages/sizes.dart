import 'package:jaspr/dom.dart';
import 'package:jaspr/jaspr.dart';

import '../components/layout.dart';
import '../content/sizes.dart';
import '../site.dart';

class SizesPage extends StatelessComponent {
  const SizesPage({super.key});

  @override
  Component build(BuildContext context) {
    return Component.fragment([
      pageHero(
        eyebrow: 'Reference',
        title: 'Store sizes',
        lede:
            'Every size Shotsmith renders, checked against the stores\' own documentation on $sizesChecked. '
            'shotsmith sizes prints the same catalog.',
      ),
      div(classes: 'doc wrap', [
        article(classes: 'prose', [
          table([
            thead([
              tr([
                th([Component.text('Size id')]),
                th([Component.text('Store')]),
                th([Component.text('Device')]),
                th([Component.text('Pixels (portrait)')]),
                th([Component.text('Default set')]),
              ]),
            ]),
            tbody([
              for (final s in storeSizes)
                tr([
                  td([
                    code([Component.text(s.id)]),
                  ]),
                  td([Component.text(s.store)]),
                  td([Component.text(s.device)]),
                  td([Component.text(s.pixels)]),
                  td([Component.text(s.isDefault ? 'yes' : '')]),
                ]),
            ]),
          ]),
          h2([Component.text('What the stores require')]),
          h3([Component.text('App Store')]),
          ul([
            li([Component.text('1 to 10 screenshots per device size, PNG or JPEG, no alpha channel.')]),
            li([
              Component.text(
                'One iPhone size is required (6.9" class, or 6.5" without it) and the 13" iPad size if the app runs '
                'on iPad; App Store Connect scales the largest size down for smaller devices.',
              ),
            ]),
            li([Component.text('Mac: 16:10, one of 1280 x 800, 1440 x 900, 2560 x 1600 or 2880 x 1800.')]),
          ]),
          h3([Component.text('Google Play')]),
          ul([
            li([
              Component.text(
                '2 to 8 screenshots per device type, PNG or JPEG, up to 8 MB each, no alpha, the long side at most '
                '2.3 times the short side.',
              ),
            ]),
            li([Component.text('Tablets: at least 4 screenshots, each side between 1,080 and 7,680 px.')]),
            li([Component.text('Feature graphic: exactly 1024 x 500.')]),
          ]),
          p([
            Component.text('Shotsmith exports opaque images only, and '),
            code([Component.text('shotsmith check')]),
            Component.text(' verifies sizes, alpha, file size and counts after a render.'),
          ]),
          h2([Component.text('Sources')]),
          ul([
            li([
              a(href: appleSpecUrl, [Component.text('Screenshot specifications')]),
              Component.text(' (App Store Connect Help)'),
            ]),
            li([
              a(href: playSpecUrl, [Component.text('Add preview assets to showcase your app')]),
              Component.text(' (Play Console Help)'),
            ]),
            li([
              a(href: repoFile('docs/store-sizes.md'), [Component.text('The store sizes guide')]),
              Component.text(' with notes on every size.'),
            ]),
          ]),
        ]),
      ]),
    ]);
  }
}
