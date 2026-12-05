import 'package:jaspr/dom.dart';
import 'package:jaspr/jaspr.dart';

import '../site.dart';

/// An image with a caption. Gallery images are rendered by `shotsmith render` from the example project;
/// editor screenshots are of the built editor in a virtual display.
Component shot(String file, String alt, String caption, {String? classes}) =>
    figure(classes: 'shot${classes == null ? '' : ' $classes'}', [
      img(src: siteLink('images/$file'), alt: alt, attributes: {'loading': 'lazy'}),
      figcaption([Component.text(caption)]),
    ]);
