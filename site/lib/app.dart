import 'package:jaspr/dom.dart';
import 'package:jaspr/jaspr.dart';
import 'package:jaspr_router/jaspr_router.dart';

import 'components/layout.dart';
import 'pages/docs.dart';
import 'pages/download.dart';
import 'pages/home.dart';
import 'pages/sizes.dart';
import 'site.dart';

/// Every page of the site. Static mode renders each route to its own HTML file.
class App extends StatelessComponent {
  const App({super.key});

  @override
  Component build(BuildContext context) {
    return Router(
      routes: [
        Route(
          path: '/',
          title: '$siteTitle: $siteTagline',
          builder: (_, _) => const Layout(active: '/', child: Home()),
        ),
        Route(
          path: '/download',
          title: 'Download · $siteTitle',
          builder: (_, _) => const Layout(active: '/download', child: DownloadPage()),
        ),
        Route(
          path: '/docs',
          title: 'Docs · $siteTitle',
          builder: (_, _) => const Layout(active: '/docs', child: DocsPage()),
        ),
        Route(
          path: '/store-sizes',
          title: 'Store sizes · $siteTitle',
          builder: (_, _) => const Layout(active: '/store-sizes', child: SizesPage()),
        ),
      ],
      errorBuilder: (_, _) => Layout(
        active: '',
        child: section(classes: 'page-hero wrap', [
          h1([Component.text('Not found')]),
          p(classes: 'lede', [
            Component.text('That page is not here. '),
            a(href: siteLink('/'), [Component.text('Back home')]),
          ]),
        ]),
      ),
    );
  }
}
