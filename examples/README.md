# Examples

`trailmix/` is the project `shotsmith new` creates: four screens of a fictional fitness app, with sample
screenshots drawn by Shotsmith (original artwork), English and German text, and a Play feature graphic.
It uses generic device frames chosen by screenshot shape (phones get a phone, tablets a tablet), a hero
group of three screenshots fanned out on the first screen, a tilted screenshot on the second, and a
panorama whose background runs across the third and fourth screens. The second screen's headline marks
a word with `==accent==`, and the same screen has a localized "New" badge.

```sh
shotsmith render examples/trailmix --out out
```

It is regenerated with `shotsmith new examples/trailmix --name Trailmix`; a test checks the committed copy
matches what the current version creates.
