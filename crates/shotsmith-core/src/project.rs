//! The project model: `shotsmith.json`, schema 1.
//!
//! All lengths are in design units (1 unit is 1/1000 of the canvas width). Unknown fields are rejected.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::color::Color;
use crate::error::{Error, Result};
use crate::fastlane::LocaleNames;
use crate::sizes::{self, SizeSpec};

/// The schema number this build writes and understands.
pub const SCHEMA_VERSION: u32 = 1;
/// Conventional project file name.
pub const PROJECT_FILE: &str = "shotsmith.json";

fn default_locale() -> String {
    "en".to_string()
}

/// A Shotsmith project.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    /// Schema number, currently 1.
    pub schema: u32,
    /// Project name.
    pub name: String,
    /// Locale used when a string has no entry for the requested locale.
    #[serde(default = "default_locale")]
    pub default_locale: String,
    /// Locales to export. Empty means just the default locale.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub locales: Vec<String>,
    /// Extra font files (relative to the project directory) made available to text styles.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fonts: Vec<String>,
    /// The template shared by every screen.
    #[serde(default)]
    pub template: Template,
    /// The screens, in export order.
    pub screens: Vec<Screen>,
    /// Export defaults.
    #[serde(default, skip_serializing_if = "ExportSettings::is_default")]
    pub export: ExportSettings,
}

/// Export defaults stored in the project.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportSettings {
    /// Size ids to export. Empty means the default set.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sizes: Vec<String>,
    /// Render portrait sizes in landscape.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub landscape: bool,
    /// Which fastlane folder names a locale gets, where the automatic choice is not the one wanted
    /// (see [`crate::fastlane::locale_name`]).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub locale_map: BTreeMap<String, LocaleNames>,
}

impl ExportSettings {
    fn is_default(&self) -> bool {
        *self == ExportSettings::default()
    }
}

/// How text and screenshot are arranged.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LayoutKind {
    /// Stack when the canvas is portrait or nearly square, side when it is wide.
    #[default]
    Auto,
    /// Text above or below the screenshot.
    Stack,
    /// Text beside the screenshot.
    Side,
}

/// Where the text block sits: `start` is the top (stack) or the left (side); `end` is the bottom or the right.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TextPosition {
    /// Top (stack) or left (side).
    #[default]
    Start,
    /// Bottom (stack) or right (side).
    End,
}

/// A gradient color stop.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stop {
    /// Position along the gradient, 0 to 1.
    pub at: f32,
    /// Color at that position.
    pub color: Color,
}

/// How a background image fills the canvas.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ImageFit {
    /// Scale to cover the canvas and crop the overflow.
    #[default]
    Cover,
    /// Scale to fit inside the canvas, filling the rest with the background color.
    Contain,
}

fn black() -> Color {
    Color::BLACK
}

fn half() -> f32 {
    0.5
}

fn default_radial_radius() -> f32 {
    0.6
}

/// A canvas background.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Background {
    /// One color.
    Solid {
        /// The color (alpha is ignored; exports are opaque).
        color: Color,
    },
    /// A linear gradient. `angle` is in degrees clockwise from "up": 0 runs bottom to top, 90 left to right, 180 top to bottom.
    Linear {
        /// Direction in degrees.
        angle: f32,
        /// At least two stops.
        stops: Vec<Stop>,
    },
    /// A radial gradient: the first stop at the center, the last at `radius` and beyond.
    Radial {
        /// Horizontal center as a fraction of the canvas width (0.5 is the middle).
        #[serde(default = "half")]
        center_x: f32,
        /// Vertical center as a fraction of the canvas height.
        #[serde(default = "half")]
        center_y: f32,
        /// Distance from the center to the last stop, as a fraction of the canvas diagonal.
        #[serde(default = "default_radial_radius")]
        radius: f32,
        /// At least two stops.
        stops: Vec<Stop>,
    },
    /// An image from the project's assets.
    Image {
        /// Path relative to the project directory.
        path: String,
        /// How it fills the canvas.
        #[serde(default)]
        fit: ImageFit,
        /// Black overlay strength from 0 to 1, to keep text readable.
        #[serde(default)]
        dim: f32,
        /// Fill color shown around a `contain` image.
        #[serde(default = "black")]
        color: Color,
    },
}

/// Horizontal text alignment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TextAlign {
    /// Left.
    Left,
    /// Centered.
    #[default]
    Center,
    /// Right.
    Right,
}

/// The look of one piece of text.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextStyle {
    /// Font family. Defaults to the bundled Inter. Families from the project's `fonts` also work.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
    /// Weight from 100 to 900 (the bundled font has 400, 600, 700 and 800).
    pub weight: u16,
    /// Font size in design units.
    pub size: f32,
    /// Text color (alpha is honored).
    pub color: Color,
    /// Alignment.
    #[serde(default)]
    pub align: TextAlign,
    /// Line height as a multiple of the font size.
    pub line_height: f32,
    /// Color of `==accent==` spans. Default: the text color.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accent: Option<Color>,
    /// Draw the text white or near-black, whichever stands out more from the pixels under it (the alpha of
    /// `color` is kept; accent spans keep their color).
    #[serde(default, skip_serializing_if = "is_false")]
    pub auto_color: bool,
    /// The most lines this text should wrap to; more is noted, or shrinks the text when the text
    /// block has `shrink`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_lines: Option<u32>,
}

fn is_false(v: &bool) -> bool {
    !*v
}

fn is_true(v: &bool) -> bool {
    *v
}

/// The smallest scale auto-shrink goes to.
pub const MIN_FIT_SCALE: f32 = 0.6;

/// A shape drawn behind the text so it reads on a busy background.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scrim {
    /// The shape.
    #[serde(default)]
    pub kind: ScrimKind,
    /// Color; alpha is the strength.
    pub color: Color,
    /// Box: space around the text. Fade: how far past the text the fade reaches. Design units.
    #[serde(default = "default_scrim_padding")]
    pub padding: f32,
    /// Corner radius of the box in design units.
    #[serde(default = "default_scrim_radius")]
    pub radius: f32,
}

fn default_scrim_padding() -> f32 {
    40.0
}

fn default_scrim_radius() -> f32 {
    28.0
}

/// The scrim's shape.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScrimKind {
    /// A rounded box around the headline and subtitle.
    #[default]
    Box,
    /// A band from the canvas edge beside the text, solid at the edge and fading out past the text.
    Fade,
}

impl Default for Scrim {
    fn default() -> Self {
        Scrim { kind: ScrimKind::Box, color: Color::rgba(0, 0, 0, 0x8c), padding: default_scrim_padding(), radius: default_scrim_radius() }
    }
}

/// Where the text block sits and how far it is from the edges.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextBlock {
    /// Which side of the screenshot the text sits on.
    #[serde(default)]
    pub position: TextPosition,
    /// Distance from the canvas edge the text starts at (stack layout), in design units.
    pub margin_y: f32,
    /// Left and right margin in design units.
    pub margin_x: f32,
    /// Gap between headline and subtitle in design units.
    pub gap: f32,
    /// Width of the text column as a fraction of the canvas width (side layout).
    pub side_width: f32,
    /// Horizontal nudge of the text in design units, applied after layout (the screenshot does not move).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub offset_x: f32,
    /// Vertical nudge of the text in design units, applied after layout.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub offset_y: f32,
    /// Scale of the text's font sizes and gap (1 is unchanged).
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub scale: f32,
    /// A shape behind the text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scrim: Option<Scrim>,
    /// The most height the headline, gap and subtitle together should take, in design units; more is
    /// noted, or shrinks the text with `shrink`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_height: Option<f32>,
    /// Make text that breaks `max_height` or a style's `max_lines` smaller, down to [`MIN_FIT_SCALE`]
    /// of its size, until it fits.
    #[serde(default, skip_serializing_if = "is_false")]
    pub shrink: bool,
}

fn is_zero(v: &f32) -> bool {
    *v == 0.0
}

fn one() -> f32 {
    1.0
}

fn is_one(v: &f32) -> bool {
    *v == 1.0
}

/// Per-screen overrides of the template's text nudge and scale. Absent fields inherit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextOverride {
    /// Override of `offset_x`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset_x: Option<f32>,
    /// Override of `offset_y`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset_y: Option<f32>,
    /// Override of `scale`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<f32>,
}

impl TextOverride {
    /// True when nothing is overridden.
    pub fn is_empty(&self) -> bool {
        *self == TextOverride::default()
    }
}

impl TextBlock {
    /// The block with `o` applied on top.
    pub fn with_override(&self, o: &TextOverride) -> TextBlock {
        TextBlock {
            offset_x: o.offset_x.unwrap_or(self.offset_x),
            offset_y: o.offset_y.unwrap_or(self.offset_y),
            scale: o.scale.unwrap_or(self.scale),
            ..self.clone()
        }
    }
}

/// A drop shadow. A fully transparent color disables it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shadow {
    /// Horizontal offset in design units.
    pub dx: f32,
    /// Vertical offset in design units.
    pub dy: f32,
    /// Blur radius in design units (a Gaussian with sigma of half this).
    pub blur: f32,
    /// Shadow color (alpha is the strength).
    pub color: Color,
}

/// Whether the screenshot runs off the canvas edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Bleed {
    /// The screenshot sits fully inside its area.
    None,
    /// The screenshot is as wide as its area allows and runs off the far edge (the bottom for text on top).
    #[default]
    Edge,
}

/// The device frame drawn around a screenshot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FrameKind {
    /// No frame: the screenshot with its own rounded corners.
    #[default]
    None,
    /// A phone, tablet or laptop, picked from the screenshot's shape.
    Auto,
    /// A modern phone: thin even bezel, rounded corners, optional camera cutout.
    Phone,
    /// A phone with a deep top and bottom bezel and a round home button.
    ClassicPhone,
    /// A tablet with an even bezel.
    Tablet,
    /// A laptop: a lid around the screen and a base below it.
    Laptop,
    /// A desktop app window with a title bar.
    Window,
    /// A frame image from the project's assets with a screen rectangle.
    Image,
}

/// The camera cutout drawn on a phone frame's screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Cutout {
    /// None.
    #[default]
    None,
    /// A pill-shaped cutout at the top center.
    Pill,
    /// A small round hole at the top center.
    Hole,
}

/// Where the screen is in a frame image, in the image's pixels.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrameScreen {
    /// Left edge.
    pub x: f32,
    /// Top edge.
    pub y: f32,
    /// Width.
    pub w: f32,
    /// Height.
    pub h: f32,
    /// Corner radius of the screen.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub radius: f32,
}

fn frame_color() -> Color {
    Color::rgb(0x2b, 0x2d, 0x31)
}

fn is_frame_color(c: &Color) -> bool {
    *c == frame_color()
}

fn frame_bezel_color() -> Color {
    Color::rgb(0x06, 0x06, 0x07)
}

fn is_frame_bezel_color(c: &Color) -> bool {
    *c == frame_bezel_color()
}

fn yes() -> bool {
    true
}

fn is_yes(v: &bool) -> bool {
    *v
}

fn is_default_cutout(c: &Cutout) -> bool {
    *c == Cutout::None
}

/// A device frame around the screenshot. Vector frames are generic shapes drawn by Shotsmith; an image
/// frame is a PNG with a transparent (or covered) screen area at `screen`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Frame {
    /// Which frame.
    #[serde(rename = "type", default)]
    pub kind: FrameKind,
    /// Body color (the title bar for a window).
    #[serde(default = "frame_color", skip_serializing_if = "is_frame_color")]
    pub color: Color,
    /// Bezel color: the face around the screen.
    #[serde(default = "frame_bezel_color", skip_serializing_if = "is_frame_bezel_color")]
    pub bezel_color: Color,
    /// Bezel thickness as a multiple of the frame's usual thickness.
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub bezel: f32,
    /// Camera cutout of a phone frame.
    #[serde(default, skip_serializing_if = "is_default_cutout")]
    pub cutout: Cutout,
    /// Side buttons on phone frames.
    #[serde(default = "yes", skip_serializing_if = "is_yes")]
    pub buttons: bool,
    /// Frame image (image frames), relative to the project directory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    /// Screen area of the frame image (image frames).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screen: Option<FrameScreen>,
}

impl Default for Frame {
    fn default() -> Self {
        Frame {
            kind: FrameKind::None,
            color: frame_color(),
            bezel_color: frame_bezel_color(),
            bezel: 1.0,
            cutout: Cutout::None,
            buttons: true,
            path: None,
            screen: None,
        }
    }
}

impl Frame {
    /// True when every field has its default (no frame).
    pub fn is_default(&self) -> bool {
        *self == Frame::default()
    }
}

/// How a screen's screenshots are arranged when it has more than one (see [`Screen::group`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Arrangement {
    /// The main screenshot in front, the others smaller behind it to the sides.
    #[default]
    Overlap,
    /// Like `overlap`, with the side screenshots fanned out.
    Fan,
    /// Side by side at the same size.
    Row,
}

fn is_default_arrangement(a: &Arrangement) -> bool {
    *a == Arrangement::Overlap
}

/// How the screenshot is drawn.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShotStyle {
    /// Space around the screenshot inside its area, in design units.
    pub padding: f32,
    /// Corner radius in design units.
    pub radius: f32,
    /// Drop shadow.
    pub shadow: Shadow,
    /// Bleed behavior.
    #[serde(default)]
    pub bleed: Bleed,
    /// Horizontal nudge in design units, applied after layout.
    #[serde(default)]
    pub offset_x: f32,
    /// Vertical nudge in design units, applied after layout.
    #[serde(default)]
    pub offset_y: f32,
    /// Scale about the screenshot's center (1 is unchanged).
    pub scale: f32,
    /// Tilt in degrees, clockwise, about the screenshot's center.
    #[serde(default)]
    pub rotation: f32,
    /// Device frame.
    #[serde(default, skip_serializing_if = "Frame::is_default")]
    pub frame: Frame,
    /// How a screen's [`group`](Screen::group) screenshots are arranged around the main one.
    #[serde(default, skip_serializing_if = "is_default_arrangement")]
    pub arrangement: Arrangement,
}

/// Per-screen overrides of the template's screenshot style. Absent fields inherit.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShotOverride {
    /// Override of `padding`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub padding: Option<f32>,
    /// Override of `radius`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius: Option<f32>,
    /// Override of `shadow`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shadow: Option<Shadow>,
    /// Override of `bleed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bleed: Option<Bleed>,
    /// Override of `offset_x`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset_x: Option<f32>,
    /// Override of `offset_y`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset_y: Option<f32>,
    /// Override of `scale`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<f32>,
    /// Override of `rotation`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotation: Option<f32>,
    /// Override of `frame` (the whole frame).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame: Option<Frame>,
    /// Override of `arrangement`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arrangement: Option<Arrangement>,
}

impl ShotOverride {
    /// True when nothing is overridden.
    pub fn is_empty(&self) -> bool {
        *self == ShotOverride::default()
    }
}

impl ShotStyle {
    /// The style with `o` applied on top.
    pub fn with_override(&self, o: &ShotOverride) -> ShotStyle {
        ShotStyle {
            padding: o.padding.unwrap_or(self.padding),
            radius: o.radius.unwrap_or(self.radius),
            shadow: o.shadow.unwrap_or(self.shadow),
            bleed: o.bleed.unwrap_or(self.bleed),
            offset_x: o.offset_x.unwrap_or(self.offset_x),
            offset_y: o.offset_y.unwrap_or(self.offset_y),
            scale: o.scale.unwrap_or(self.scale),
            rotation: o.rotation.unwrap_or(self.rotation),
            frame: o.frame.clone().unwrap_or_else(|| self.frame.clone()),
            arrangement: o.arrangement.unwrap_or(self.arrangement),
        }
    }
}

/// The template shared by every screen.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Template {
    /// Layout kind.
    #[serde(default)]
    pub layout: LayoutKind,
    /// Scale applied to every design unit in the side layout, so one template fits the short feature graphic.
    #[serde(default = "default_side_scale")]
    pub side_scale: f32,
    /// Background.
    pub background: Background,
    /// Headline style.
    pub headline: TextStyle,
    /// Subtitle style.
    pub subtitle: TextStyle,
    /// Text block placement.
    pub text: TextBlock,
    /// Screenshot style.
    pub shot: ShotStyle,
    /// In right-to-left locales (Arabic, Hebrew, Persian, Urdu, ...), swap left and right text alignment
    /// and put the side layout's text column on the other side.
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub mirror_rtl: bool,
}

fn default_side_scale() -> f32 {
    0.5
}

impl Default for Template {
    fn default() -> Self {
        Template {
            layout: LayoutKind::Auto,
            side_scale: default_side_scale(),
            background: Background::Linear {
                angle: 160.0,
                stops: vec![Stop { at: 0.0, color: Color::rgb(0x1b, 0x2a, 0x6b) }, Stop { at: 1.0, color: Color::rgb(0x6a, 0x3c, 0xc9) }],
            },
            headline: TextStyle {
                family: None,
                weight: 800,
                size: 84.0,
                color: Color::WHITE,
                align: TextAlign::Center,
                line_height: 1.08,
                accent: None,
                auto_color: false,
                max_lines: None,
            },
            subtitle: TextStyle {
                family: None,
                weight: 600,
                size: 40.0,
                color: Color::rgba(255, 255, 255, 0xd9),
                align: TextAlign::Center,
                line_height: 1.3,
                accent: None,
                auto_color: false,
                max_lines: None,
            },
            text: TextBlock {
                position: TextPosition::Start,
                margin_y: 120.0,
                margin_x: 70.0,
                gap: 26.0,
                side_width: 0.46,
                offset_x: 0.0,
                offset_y: 0.0,
                scale: 1.0,
                scrim: None,
                max_height: None,
                shrink: false,
            },
            shot: ShotStyle {
                padding: 90.0,
                radius: 70.0,
                shadow: Shadow { dx: 0.0, dy: 30.0, blur: 80.0, color: Color::rgba(0, 0, 0, 0x66) },
                bleed: Bleed::Edge,
                offset_x: 0.0,
                offset_y: 0.0,
                scale: 1.0,
                rotation: 0.0,
                frame: Frame::default(),
                arrangement: Arrangement::Overlap,
            },
            mirror_rtl: true,
        }
    }
}

/// Text that may differ per locale: a plain string applies to every locale; a map gives one string per locale.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Localized {
    /// The same in every locale.
    All(String),
    /// One string per locale code.
    ByLocale(BTreeMap<String, String>),
}

impl Default for Localized {
    fn default() -> Self {
        Localized::ByLocale(BTreeMap::new())
    }
}

impl Localized {
    /// The string for `locale`, falling back to `default_locale`.
    pub fn get(&self, locale: &str, default_locale: &str) -> Option<&str> {
        match self {
            Localized::All(s) => Some(s),
            Localized::ByLocale(m) => m.get(locale).or_else(|| m.get(default_locale)).map(String::as_str),
        }
    }

    /// True if the string is defined for `locale` itself (no fallback).
    pub fn has(&self, locale: &str) -> bool {
        match self {
            Localized::All(_) => true,
            Localized::ByLocale(m) => m.contains_key(locale),
        }
    }

    /// Every string, whatever its locale.
    pub fn texts(&self) -> Vec<&str> {
        match self {
            Localized::All(s) => vec![s.as_str()],
            Localized::ByLocale(m) => m.values().map(String::as_str).collect(),
        }
    }

    /// True when there is no text at all.
    pub fn is_empty(&self) -> bool {
        match self {
            Localized::All(s) => s.is_empty(),
            Localized::ByLocale(m) => m.is_empty(),
        }
    }
}

/// Which screenshot a screen uses.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ScreenshotRef {
    /// One image for every size.
    Path(String),
    /// Images by size id or class (`phone`, `tablet`, `wide`), with an optional `default`.
    ByClass(BTreeMap<String, String>),
}

impl ScreenshotRef {
    /// The path to use for a size: the size id, then its class, then `default`.
    pub fn resolve(&self, size: &SizeSpec) -> Option<&str> {
        match self {
            ScreenshotRef::Path(p) => Some(p),
            ScreenshotRef::ByClass(m) => [size.id, size.class.name(), "default"].iter().find_map(|k| m.get(*k)).map(String::as_str),
        }
    }

    /// Every path mentioned.
    pub fn paths(&self) -> Vec<&str> {
        match self {
            ScreenshotRef::Path(p) => vec![p.as_str()],
            ScreenshotRef::ByClass(m) => m.values().map(String::as_str).collect(),
        }
    }
}

/// How many screenshots a screen's group can add to the main one.
pub const MAX_GROUP: usize = 2;

/// One screen of the listing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Screen {
    /// Short id used in file names: lowercase letters, digits, `-` and `_`.
    pub id: String,
    /// The screenshot.
    pub screenshot: ScreenshotRef,
    /// Up to two more screenshots shown with the main one, arranged by the shot style's `arrangement`
    /// (a hero image of several screens).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub group: Vec<ScreenshotRef>,
    /// Headline text.
    #[serde(default, skip_serializing_if = "Localized::is_empty")]
    pub headline: Localized,
    /// Subtitle text.
    #[serde(default, skip_serializing_if = "Localized::is_empty")]
    pub subtitle: Localized,
    /// Background override for this screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<Background>,
    /// Screenshot style override for this screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shot: Option<ShotOverride>,
    /// Text nudge and scale override for this screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<TextOverride>,
    /// Sizes this screen renders at: size ids, classes or stores. Absent means every size that is not opt-in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sizes: Option<Vec<String>>,
    /// Number of screens, starting with this one, that share one continuous canvas (a panorama across
    /// adjacent store images). `1`, the default, is an ordinary screen.
    #[serde(default = "one_screen", skip_serializing_if = "is_one_screen")]
    pub panorama: u32,
    /// What changes in one locale, by locale code: its own screenshots (the app's UI in that language),
    /// background, and screenshot and text adjustments.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub by_locale: BTreeMap<String, LocaleOverride>,
    /// Badges and callouts drawn over everything else.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub badges: Vec<Badge>,
}

/// The most badges one screen can have.
pub const MAX_BADGES: usize = 4;

/// A small label over the image ("New", "4.9 ★"), optionally pointing at a spot in the screenshot (a
/// callout).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Badge {
    /// The text, per locale like a headline. Rich text markup works.
    pub text: Localized,
    /// The shape.
    #[serde(default)]
    pub kind: BadgeKind,
    /// Center of the badge as a fraction of the canvas width.
    pub x: f32,
    /// Center of the badge as a fraction of the canvas height.
    pub y: f32,
    /// Font size in design units.
    #[serde(default = "default_badge_size")]
    pub size: f32,
    /// Font weight.
    #[serde(default = "default_badge_weight")]
    pub weight: u16,
    /// Font family. Default: the headline's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
    /// Fill color.
    #[serde(default = "default_badge_color")]
    pub color: Color,
    /// Text color.
    #[serde(default = "default_badge_text_color")]
    pub text_color: Color,
    /// Callouts: the spot the badge points at, as fractions of the main screenshot's width and height
    /// (it follows the screenshot as it moves, scales and tilts).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pointer: Option<Pointer>,
}

/// A spot in the screenshot, as fractions of its width and height.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pointer {
    /// From the left edge, 0 to 1.
    pub x: f32,
    /// From the top edge, 0 to 1.
    pub y: f32,
}

/// A badge's shape.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BadgeKind {
    /// Fully rounded ends.
    #[default]
    Pill,
    /// A rectangle with small rounded corners.
    Label,
}

fn default_badge_size() -> f32 {
    34.0
}

fn default_badge_weight() -> u16 {
    700
}

fn default_badge_color() -> Color {
    Color::rgb(0xff, 0xd6, 0x0a)
}

fn default_badge_text_color() -> Color {
    Color::rgb(0x11, 0x14, 0x18)
}

impl Badge {
    /// A pill badge with the default colors at (`x`, `y`).
    pub fn new(text: &str, x: f32, y: f32) -> Badge {
        Badge {
            text: Localized::All(text.to_string()),
            kind: BadgeKind::Pill,
            x,
            y,
            size: default_badge_size(),
            weight: default_badge_weight(),
            family: None,
            color: default_badge_color(),
            text_color: default_badge_text_color(),
            pointer: None,
        }
    }
}

/// A screen's changes for one locale. Absent fields keep the screen's own value; `shot` and `text`
/// are applied field by field on top of the screen's overrides.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LocaleOverride {
    /// The screenshot in this locale.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screenshot: Option<ScreenshotRef>,
    /// The group screenshots in this locale.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<Vec<ScreenshotRef>>,
    /// The background in this locale.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<Background>,
    /// Screenshot style changes in this locale.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shot: Option<ShotOverride>,
    /// Text nudge and scale changes in this locale.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<TextOverride>,
}

impl LocaleOverride {
    /// True when nothing is overridden.
    pub fn is_empty(&self) -> bool {
        *self == LocaleOverride::default()
    }
}

impl ShotOverride {
    /// These overrides with `o`'s set fields on top.
    pub fn merged(&self, o: &ShotOverride) -> ShotOverride {
        ShotOverride {
            padding: o.padding.or(self.padding),
            radius: o.radius.or(self.radius),
            shadow: o.shadow.or(self.shadow),
            bleed: o.bleed.or(self.bleed),
            offset_x: o.offset_x.or(self.offset_x),
            offset_y: o.offset_y.or(self.offset_y),
            scale: o.scale.or(self.scale),
            rotation: o.rotation.or(self.rotation),
            frame: o.frame.clone().or_else(|| self.frame.clone()),
            arrangement: o.arrangement.or(self.arrangement),
        }
    }
}

impl TextOverride {
    /// These overrides with `o`'s set fields on top.
    pub fn merged(&self, o: &TextOverride) -> TextOverride {
        TextOverride { offset_x: o.offset_x.or(self.offset_x), offset_y: o.offset_y.or(self.offset_y), scale: o.scale.or(self.scale) }
    }
}

fn one_screen() -> u32 {
    1
}

fn is_one_screen(n: &u32) -> bool {
    *n == 1
}

/// The most screens one panorama can span.
pub const MAX_PANORAMA: u32 = 5;

impl Screen {
    /// A screen with one screenshot for every size and no text.
    pub fn new(id: &str, screenshot: &str) -> Screen {
        Screen {
            id: id.to_string(),
            screenshot: ScreenshotRef::Path(screenshot.to_string()),
            group: Vec::new(),
            headline: Localized::default(),
            subtitle: Localized::default(),
            background: None,
            shot: None,
            text: None,
            sizes: None,
            panorama: 1,
            by_locale: BTreeMap::new(),
            badges: Vec::new(),
        }
    }

    /// The template's text block with this screen's override applied.
    pub fn text_block(&self, template: &Template) -> TextBlock {
        template.text.with_override(&self.text.unwrap_or_default())
    }

    /// The screen as it renders in `locale`: its `by_locale` entry for that locale applied (and every
    /// `by_locale` entry dropped). Borrowed when the locale has no entry.
    pub fn for_locale(&self, locale: &str) -> std::borrow::Cow<'_, Screen> {
        let Some(o) = self.by_locale.get(locale) else { return std::borrow::Cow::Borrowed(self) };
        let mut s = self.clone();
        s.by_locale.clear();
        if let Some(v) = &o.screenshot {
            s.screenshot = v.clone();
        }
        if let Some(v) = &o.group {
            s.group = v.clone();
        }
        if let Some(v) = &o.background {
            s.background = Some(v.clone());
        }
        if let Some(v) = &o.shot {
            s.shot = Some(s.shot.unwrap_or_default().merged(v));
        }
        if let Some(v) = &o.text {
            s.text = Some(s.text.unwrap_or_default().merged(v));
        }
        std::borrow::Cow::Owned(s)
    }

    /// The template's screenshot style with this screen's override applied.
    pub fn shot_style(&self, template: &Template) -> ShotStyle {
        template.shot.with_override(&self.shot.clone().unwrap_or_default())
    }

    /// True if this screen renders at `size`.
    pub fn applies_to(&self, size: &SizeSpec) -> bool {
        match &self.sizes {
            Some(list) => list.iter().any(|n| size.matches(n)),
            None => !size.opt_in,
        }
    }
}

/// How serious a validation finding is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    /// Rendering would fail or produce a wrong result.
    Error,
    /// Rendering works but something is probably unintended.
    Warning,
}

/// One validation finding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Issue {
    /// Severity.
    pub severity: Severity,
    /// What is wrong, where.
    pub message: String,
}

impl std::fmt::Display for Issue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let tag = match self.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        write!(f, "{tag}: {}", self.message)
    }
}

/// Checks that a project-relative asset path is relative and stays inside the project directory.
pub fn check_asset_path(path: &str) -> std::result::Result<(), String> {
    use std::path::Component;
    if path.is_empty() {
        return Err("asset path is empty".into());
    }
    let p = Path::new(path);
    if p.is_absolute() || path.starts_with('/') || path.starts_with('\\') || path.contains(':') {
        return Err(format!("asset path {path:?} must be relative to the project directory"));
    }
    if p.components().any(|c| matches!(c, Component::ParentDir | Component::RootDir | Component::Prefix(_))) {
        return Err(format!("asset path {path:?} must stay inside the project directory"));
    }
    Ok(())
}

/// True for a plausible locale code: up to 16 ASCII letters, digits, `-` or `_`.
pub fn valid_locale(l: &str) -> bool {
    !l.is_empty() && l.len() <= 16 && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 48 && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
}

impl Project {
    /// A new empty project with the default template.
    pub fn new(name: &str) -> Project {
        Project {
            schema: SCHEMA_VERSION,
            name: name.to_string(),
            default_locale: default_locale(),
            locales: Vec::new(),
            fonts: Vec::new(),
            template: Template::default(),
            screens: Vec::new(),
            export: ExportSettings::default(),
        }
    }

    /// Parses project JSON, checking the schema number first so a newer file gets a clear message.
    pub fn from_json(text: &str) -> Result<Project> {
        let value: serde_json::Value = serde_json::from_str(text).map_err(|e| Error::Json(e.to_string()))?;
        match value.get("schema").and_then(|s| s.as_u64()) {
            Some(n) if n > u64::from(SCHEMA_VERSION) => return Err(Error::Schema { found: n, supported: SCHEMA_VERSION }),
            Some(n) if n >= 1 => {}
            Some(_) | None => return Err(Error::Json("missing or invalid \"schema\" (expected 1)".into())),
        }
        serde_json::from_value(value).map_err(|e| Error::Json(e.to_string()))
    }

    /// Pretty JSON with a trailing newline, stable for git.
    pub fn to_json(&self) -> String {
        let mut s = serde_json::to_string_pretty(self).expect("project serializes");
        s.push('\n');
        s
    }

    /// Reads a project file. Returns the project and its directory (the base for asset paths).
    pub fn load(path: &Path) -> Result<(Project, PathBuf)> {
        let text = std::fs::read_to_string(path).map_err(|e| Error::io(path, e))?;
        let project = Project::from_json(&text).map_err(|e| match e {
            Error::Json(m) => Error::Json(format!("{}: {m}", path.display())),
            other => other,
        })?;
        let dir = path.parent().filter(|p| !p.as_os_str().is_empty()).map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from("."));
        Ok((project, dir))
    }

    /// Writes the project file.
    pub fn save(&self, path: &Path) -> Result<()> {
        std::fs::write(path, self.to_json()).map_err(|e| Error::io(path, e))
    }

    /// The locales to export: `locales`, or just the default locale.
    pub fn export_locales(&self) -> Vec<String> {
        if self.locales.is_empty() { vec![self.default_locale.clone()] } else { self.locales.clone() }
    }

    /// Every asset path the project mentions (fonts, screenshots, background images), sorted, without duplicates.
    pub fn asset_paths(&self) -> Vec<&str> {
        let mut paths: Vec<&str> = self.fonts.iter().map(String::as_str).collect();
        for s in &self.screens {
            paths.extend(s.screenshot.paths());
            paths.extend(s.group.iter().flat_map(ScreenshotRef::paths));
            if let Some(Background::Image { path, .. }) = &s.background {
                paths.push(path);
            }
            if let Some(path) = s.shot.as_ref().and_then(|o| o.frame.as_ref()).and_then(|f| f.path.as_deref()) {
                paths.push(path);
            }
            for o in s.by_locale.values() {
                paths.extend(o.screenshot.iter().flat_map(ScreenshotRef::paths));
                paths.extend(o.group.iter().flatten().flat_map(ScreenshotRef::paths));
                if let Some(Background::Image { path, .. }) = &o.background {
                    paths.push(path);
                }
                if let Some(path) = o.shot.as_ref().and_then(|o| o.frame.as_ref()).and_then(|f| f.path.as_deref()) {
                    paths.push(path);
                }
            }
        }
        if let Background::Image { path, .. } = &self.template.background {
            paths.push(path);
        }
        if let Some(path) = self.template.shot.frame.path.as_deref() {
            paths.push(path);
        }
        paths.sort_unstable();
        paths.dedup();
        paths
    }

    /// The screens sharing a canvas with screen `i` when it is part of a panorama: the leader's index up to
    /// the last member, clamped to the project.
    pub fn panorama_range(&self, i: usize) -> Option<std::ops::Range<usize>> {
        if i >= self.screens.len() {
            return None;
        }
        (0..=i).rev().find_map(|l| {
            let n = self.screens[l].panorama.max(1) as usize;
            (n > 1 && l + n > i).then(|| l..(l + n).min(self.screens.len()))
        })
    }

    /// Checks the project. Pass the project directory to also check that asset files exist.
    pub fn validate(&self, base_dir: Option<&Path>) -> Vec<Issue> {
        let mut out = Vec::new();
        let err = |out: &mut Vec<Issue>, m: String| out.push(Issue { severity: Severity::Error, message: m });
        let warn = |out: &mut Vec<Issue>, m: String| out.push(Issue { severity: Severity::Warning, message: m });

        if self.schema != SCHEMA_VERSION {
            err(&mut out, format!("schema is {}, expected {SCHEMA_VERSION}", self.schema));
        }
        if self.name.trim().is_empty() {
            err(&mut out, "name is empty".into());
        }
        if !valid_locale(&self.default_locale) {
            err(&mut out, format!("default_locale {:?} is not a valid locale code", self.default_locale));
        }
        for l in &self.locales {
            if !valid_locale(l) {
                err(&mut out, format!("locale {l:?} is not a valid locale code"));
            }
        }
        if !self.locales.is_empty() && !self.locales.contains(&self.default_locale) {
            err(&mut out, format!("locales must include the default locale {:?}", self.default_locale));
        }
        let mut seen_locales = std::collections::HashSet::new();
        for l in &self.locales {
            if !seen_locales.insert(l) {
                err(&mut out, format!("locale {l:?} is listed twice"));
            }
        }
        if self.screens.is_empty() {
            err(&mut out, "the project has no screens".into());
        }
        for s in &self.export.sizes {
            if sizes::find(s).is_none() {
                err(&mut out, format!("export.sizes: unknown size {s:?} (see `shotsmith sizes`)"));
            }
        }

        self.validate_template(&self.template, "template", &mut out);

        let mut ids = std::collections::HashSet::new();
        for (i, s) in self.screens.iter().enumerate() {
            let at = format!("screens[{i}] ({})", s.id);
            if !valid_id(&s.id) {
                err(&mut out, format!("screens[{i}]: id {:?} must be lowercase letters, digits, '-' or '_' (1 to 48 characters)", s.id));
            }
            if !ids.insert(s.id.as_str()) {
                err(&mut out, format!("{at}: duplicate screen id"));
            }
            for p in s.screenshot.paths().into_iter().chain(s.group.iter().flat_map(ScreenshotRef::paths)) {
                if let Err(m) = check_asset_path(p) {
                    err(&mut out, format!("{at}: {m}"));
                }
            }
            if s.group.len() > MAX_GROUP {
                err(&mut out, format!("{at}: group has {} screenshots; at most {MAX_GROUP} can join the main one", s.group.len()));
            }
            if let ScreenshotRef::ByClass(m) = &s.screenshot {
                for k in m.keys() {
                    if k != "default" && !sizes::CATALOG.iter().any(|z| z.id == k || z.class.name() == k) {
                        err(&mut out, format!("{at}: screenshot key {k:?} is not a size id, a class (phone, tablet, wide) or \"default\""));
                    }
                }
            }
            if let Some(bg) = &s.background {
                self.validate_background(bg, &format!("{at} background"), &mut out);
            }
            if let Some(list) = &s.sizes {
                for n in list {
                    if !sizes::CATALOG.iter().any(|z| z.matches(n)) {
                        err(&mut out, format!("{at}: sizes entry {n:?} matches no size, class or store"));
                    }
                }
            }
            if let Some(o) = &s.shot {
                let merged = self.template.shot.with_override(o);
                Self::validate_shot(&merged, &at, &mut out);
            }
            if s.text.is_some() {
                Self::validate_text_nudge(&s.text_block(&self.template), &at, &mut out);
            }
            self.validate_screenshots(s, &at, &mut out);
            for (loc, o) in &s.by_locale {
                let at = format!("{at} in {loc}");
                if !valid_locale(loc) {
                    err(&mut out, format!("{at}: {loc:?} is not a valid locale code"));
                } else if !self.export_locales().contains(loc) {
                    warn(&mut out, format!("{at}: {loc:?} is not one of the project's locales, so this entry is never used"));
                }
                for p in o.screenshot.iter().chain(o.group.iter().flatten()).flat_map(ScreenshotRef::paths) {
                    if let Err(m) = check_asset_path(p) {
                        err(&mut out, format!("{at}: {m}"));
                    }
                }
                if o.group.as_ref().is_some_and(|g| g.len() > MAX_GROUP) {
                    err(&mut out, format!("{at}: group has more than {MAX_GROUP} screenshots"));
                }
                if let Some(bg) = &o.background {
                    self.validate_background(bg, &format!("{at} background"), &mut out);
                }
                let m = s.for_locale(loc);
                if o.shot.is_some() {
                    Self::validate_shot(&m.shot_style(&self.template), &at, &mut out);
                }
                if o.text.is_some() {
                    Self::validate_text_nudge(&m.text_block(&self.template), &at, &mut out);
                }
                if o.screenshot.is_some() || o.group.is_some() {
                    self.validate_screenshots(&m, &at, &mut out);
                }
            }
            if s.headline.is_empty() && s.subtitle.is_empty() {
                warn(&mut out, format!("{at}: no headline or subtitle"));
            }
            if !(1..=MAX_PANORAMA).contains(&s.panorama) {
                err(&mut out, format!("{at}: panorama must be between 1 and {MAX_PANORAMA} screens"));
            } else if s.panorama > 1 {
                if i + s.panorama as usize > self.screens.len() {
                    err(&mut out, format!("{at}: panorama of {} screens runs past the last screen", s.panorama));
                }
                for m in (i + 1..i + s.panorama as usize).filter_map(|m| self.screens.get(m)) {
                    if m.panorama > 1 {
                        err(&mut out, format!("{at}: screen {:?} is inside this panorama and cannot start another", m.id));
                    }
                    if m.background.is_some() {
                        warn(
                            &mut out,
                            format!("{at}: screen {:?} has its own background, which a panorama ignores (the first screen's is used)", m.id),
                        );
                    }
                }
            }
            if s.badges.len() > MAX_BADGES {
                err(&mut out, format!("{at}: {} badges; at most {MAX_BADGES}", s.badges.len()));
            }
            for (k, b) in s.badges.iter().enumerate() {
                let at = format!("{at} badge {}", k + 1);
                if b.text.is_empty() {
                    warn(&mut out, format!("{at}: no text"));
                }
                if !(-0.5..=1.5).contains(&b.x) || !(-0.5..=1.5).contains(&b.y) {
                    err(&mut out, format!("{at}: x and y must be between -0.5 and 1.5 (fractions of the canvas)"));
                }
                if !(1.0..=1000.0).contains(&b.size) || !(100..=900).contains(&b.weight) {
                    err(&mut out, format!("{at}: size must be between 1 and 1000 and weight between 100 and 900"));
                }
                if let Some(pt) = b.pointer
                    && (!(-1.0..=2.0).contains(&pt.x) || !(-1.0..=2.0).contains(&pt.y))
                {
                    err(&mut out, format!("{at}: pointer x and y must be between -1 and 2 (fractions of the screenshot)"));
                }
                let contrast = b.text_color.over(b.color.over(Color::WHITE)).contrast(b.color.over(Color::WHITE));
                if contrast < 3.0 {
                    warn(&mut out, format!("{at}: text color {} on {} has a contrast of {contrast:.1}:1, below 3:1", b.text_color, b.color));
                }
                for locale in self.export_locales() {
                    if !b.text.is_empty() && !b.text.has(&locale) {
                        warn(&mut out, format!("{at}: text has no {locale:?} text (falls back to {:?})", self.default_locale));
                    }
                }
            }
            for locale in self.export_locales() {
                if !s.headline.is_empty() && !s.headline.has(&locale) {
                    warn(&mut out, format!("{at}: headline has no {locale:?} text (falls back to {:?})", self.default_locale));
                }
                if !s.subtitle.is_empty() && !s.subtitle.has(&locale) {
                    warn(&mut out, format!("{at}: subtitle has no {locale:?} text (falls back to {:?})", self.default_locale));
                }
            }
            for (name, l) in [("headline", &s.headline), ("subtitle", &s.subtitle)] {
                if let Localized::ByLocale(m) = l {
                    for k in m.keys() {
                        if !valid_locale(k) {
                            err(&mut out, format!("{at}: {name} has an invalid locale code {k:?}"));
                        } else if !self.locales.is_empty() && !self.locales.contains(k) {
                            warn(&mut out, format!("{at}: {name} has text for {k:?}, which is not in locales"));
                        }
                    }
                }
            }
        }

        for f in &self.fonts {
            if let Err(m) = check_asset_path(f) {
                err(&mut out, format!("fonts: {m}"));
            }
        }

        for (loc, names) in &self.export.locale_map {
            if !self.export_locales().contains(loc) {
                warn(&mut out, format!("export.locale_map: {loc:?} is not a locale of the project"));
            }
            for (n, list, what) in
                [(&names.app_store, crate::fastlane::DELIVER_LANGUAGES, "deliver"), (&names.play, crate::fastlane::PLAY_LANGUAGES, "supply")]
            {
                if let Some(n) = n.as_deref().filter(|n| !list.contains(n)) {
                    warn(&mut out, format!("export.locale_map {loc:?}: {n:?} is not a language {what} knows"));
                }
            }
        }

        // Store limits: how many images each exported size gets.
        if !self.screens.is_empty() {
            let selected: Vec<&SizeSpec> = if self.export.sizes.is_empty() {
                sizes::defaults().collect()
            } else {
                self.export.sizes.iter().filter_map(|s| sizes::find(s)).collect()
            };
            for size in selected {
                let n = self.screens.iter().filter(|s| s.applies_to(size)).count();
                // An opt-in size nothing is made for is simply not exported.
                if n == 0 && size.opt_in {
                    continue;
                }
                if let Some(m) = crate::store::check_count(size, n) {
                    warn(&mut out, format!("{}: {m}", size.id));
                }
            }
        }

        if let Some(base) = base_dir {
            for p in self.asset_paths() {
                if check_asset_path(p).is_ok() && !base.join(p).is_file() {
                    err(&mut out, format!("asset {p:?} not found in the project directory"));
                }
            }
        }
        out
    }

    fn validate_template(&self, t: &Template, at: &str, out: &mut Vec<Issue>) {
        let err = |out: &mut Vec<Issue>, m: String| out.push(Issue { severity: Severity::Error, message: m });
        if !(0.05..=4.0).contains(&t.side_scale) {
            err(out, format!("{at}: side_scale must be between 0.05 and 4"));
        }
        self.validate_background(&t.background, &format!("{at} background"), out);
        for (name, st) in [("headline", &t.headline), ("subtitle", &t.subtitle)] {
            if !(1.0..=1000.0).contains(&st.size) {
                err(out, format!("{at}: {name}.size must be between 1 and 1000"));
            }
            if !(100..=900).contains(&st.weight) {
                err(out, format!("{at}: {name}.weight must be between 100 and 900"));
            }
            if !(0.5..=4.0).contains(&st.line_height) {
                err(out, format!("{at}: {name}.line_height must be between 0.5 and 4"));
            }
        }
        if !(0.1..=1.0).contains(&t.text.side_width) {
            err(out, format!("{at}: text.side_width must be between 0.1 and 1"));
        }
        for (n, v) in [("margin_x", t.text.margin_x), ("margin_y", t.text.margin_y), ("gap", t.text.gap)] {
            if !(0.0..=2000.0).contains(&v) {
                err(out, format!("{at}: text.{n} must be between 0 and 2000"));
            }
        }
        Self::validate_text_nudge(&t.text, at, out);
        if t.text.max_height.is_some_and(|m| !(m.is_finite() && m > 0.0)) {
            err(out, format!("{at}: text.max_height must be more than 0"));
        }
        for (n, st) in [("headline", &t.headline), ("subtitle", &t.subtitle)] {
            if st.max_lines == Some(0) {
                err(out, format!("{at}: {n}.max_lines must be at least 1"));
            }
        }
        if let Some(sc) = &t.text.scrim
            && !(sc.padding.is_finite() && (0.0..=2000.0).contains(&sc.padding) && sc.radius.is_finite() && (0.0..=1000.0).contains(&sc.radius))
        {
            err(out, format!("{at}: text.scrim padding must be between 0 and 2000 and radius between 0 and 1000"));
        }
        Self::validate_shot(&t.shot, at, out);
    }

    /// Every size the screen renders at needs a screenshot.
    fn validate_screenshots(&self, s: &Screen, at: &str, out: &mut Vec<Issue>) {
        for size in sizes::CATALOG.iter().filter(|z| s.applies_to(z)) {
            let wanted = self.export.sizes.is_empty() && size.default || self.export.sizes.iter().any(|x| x == size.id) || s.sizes.is_some();
            if wanted && s.group.iter().any(|g| g.resolve(size).is_none()) {
                out.push(Issue {
                    severity: Severity::Warning,
                    message: format!("{at}: a group screenshot has no entry for size {} and is left out there", size.id),
                });
            }
            if wanted && s.screenshot.resolve(size).is_none() {
                let c = size.class.name();
                out.push(Issue {
                    severity: Severity::Warning,
                    message: format!("{at}: no screenshot for size {} (class {c}); add a \"{c}\" or \"default\" entry", size.id),
                });
            }
        }
    }

    fn validate_text_nudge(t: &TextBlock, at: &str, out: &mut Vec<Issue>) {
        let err = |out: &mut Vec<Issue>, m: String| out.push(Issue { severity: Severity::Error, message: m });
        if !(0.1..=5.0).contains(&t.scale) {
            err(out, format!("{at}: text.scale must be between 0.1 and 5"));
        }
        for (n, v) in [("offset_x", t.offset_x), ("offset_y", t.offset_y)] {
            if !v.is_finite() || v.abs() > 5000.0 {
                err(out, format!("{at}: text.{n} must be a number between -5000 and 5000"));
            }
        }
    }

    fn validate_shot(s: &ShotStyle, at: &str, out: &mut Vec<Issue>) {
        let err = |out: &mut Vec<Issue>, m: String| out.push(Issue { severity: Severity::Error, message: m });
        if !(0.0..=1000.0).contains(&s.padding) {
            err(out, format!("{at}: shot.padding must be between 0 and 1000"));
        }
        if !(0.0..=1000.0).contains(&s.radius) {
            err(out, format!("{at}: shot.radius must be between 0 and 1000"));
        }
        if !(0.0..=1000.0).contains(&s.shadow.blur) {
            err(out, format!("{at}: shot.shadow.blur must be between 0 and 1000"));
        }
        if !(0.05..=5.0).contains(&s.scale) {
            err(out, format!("{at}: shot.scale must be between 0.05 and 5"));
        }
        if !(-180.0..=180.0).contains(&s.rotation) {
            err(out, format!("{at}: shot.rotation must be between -180 and 180 degrees"));
        }
        for (n, v) in [("offset_x", s.offset_x), ("offset_y", s.offset_y), ("shadow.dx", s.shadow.dx), ("shadow.dy", s.shadow.dy)] {
            if !v.is_finite() || v.abs() > 5000.0 {
                err(out, format!("{at}: shot.{n} must be a number between -5000 and 5000"));
            }
        }
        let f = &s.frame;
        if !(0.2..=4.0).contains(&f.bezel) {
            err(out, format!("{at}: shot.frame.bezel must be between 0.2 and 4"));
        }
        if f.kind == FrameKind::Image {
            match &f.path {
                None => err(out, format!("{at}: an image frame needs a \"path\" to the frame image")),
                Some(p) => {
                    if let Err(m) = check_asset_path(p) {
                        err(out, format!("{at}: shot.frame: {m}"));
                    }
                }
            }
            match f.screen {
                None => err(out, format!("{at}: an image frame needs a \"screen\" rectangle (x, y, w, h in the image's pixels)")),
                Some(r) => {
                    if !(r.x >= 0.0
                        && r.y >= 0.0
                        && r.w >= 1.0
                        && r.h >= 1.0
                        && r.radius >= 0.0
                        && r.x.is_finite()
                        && r.y.is_finite()
                        && r.w.is_finite()
                        && r.h.is_finite())
                    {
                        err(out, format!("{at}: shot.frame.screen needs x and y of 0 or more, w and h of at least 1 and a radius of 0 or more"));
                    }
                }
            }
        }
    }

    fn validate_background(&self, bg: &Background, at: &str, out: &mut Vec<Issue>) {
        let err = |out: &mut Vec<Issue>, m: String| out.push(Issue { severity: Severity::Error, message: m });
        match bg {
            Background::Solid { color } => {
                if color.a != 255 {
                    out.push(Issue { severity: Severity::Warning, message: format!("{at}: color alpha is ignored; exports are opaque") });
                }
            }
            Background::Linear { angle, stops } => {
                if !angle.is_finite() {
                    err(out, format!("{at}: angle must be a number"));
                }
                Self::validate_stops(stops, at, out);
            }
            Background::Radial { center_x, center_y, radius, stops } => {
                if !(-2.0..=3.0).contains(center_x) || !(-2.0..=3.0).contains(center_y) {
                    err(out, format!("{at}: center_x and center_y must be between -2 and 3"));
                }
                if !(0.01..=4.0).contains(radius) {
                    err(out, format!("{at}: radius must be between 0.01 and 4"));
                }
                Self::validate_stops(stops, at, out);
            }
            Background::Image { path, dim, .. } => {
                if let Err(m) = check_asset_path(path) {
                    err(out, format!("{at}: {m}"));
                }
                if !(0.0..=1.0).contains(dim) {
                    err(out, format!("{at}: dim must be between 0 and 1"));
                }
            }
        }
    }

    fn validate_stops(stops: &[Stop], at: &str, out: &mut Vec<Issue>) {
        let err = |out: &mut Vec<Issue>, m: String| out.push(Issue { severity: Severity::Error, message: m });
        if stops.len() < 2 {
            err(out, format!("{at}: a gradient needs at least two stops"));
        }
        if stops.iter().any(|s| !(0.0..=1.0).contains(&s.at)) {
            err(out, format!("{at}: stop positions must be between 0 and 1"));
        }
        if stops.windows(2).any(|w| w[1].at < w[0].at) {
            err(out, format!("{at}: stops must be in increasing order"));
        }
    }

    /// True if any validation finding is an error.
    pub fn has_errors(issues: &[Issue]) -> bool {
        issues.iter().any(|i| i.severity == Severity::Error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Project {
        let mut p = Project::new("Demo");
        p.screens.push(Screen {
            id: "home".into(),
            screenshot: ScreenshotRef::Path("assets/home.png".into()),
            group: Vec::new(),
            headline: Localized::All("Hello".into()),
            subtitle: Localized::default(),
            background: None,
            shot: None,
            text: None,
            sizes: None,
            panorama: 1,
            by_locale: BTreeMap::new(),
            badges: Vec::new(),
        });
        p
    }

    /// The findings, without the store count warnings a one-screen test project always gets.
    fn messages(p: &Project) -> Vec<String> {
        p.validate(None).into_iter().map(|i| i.to_string()).filter(|m| !is_count(m)).collect()
    }

    fn is_count(m: &str) -> bool {
        (m.contains("Google Play") || m.contains("the App Store")) && (m.contains(" needs at least ") || m.contains(" takes at most "))
    }

    #[test]
    fn store_counts_are_checked_for_the_exported_sizes() {
        let mut p = sample();
        let all: Vec<String> = p.validate(None).into_iter().map(|i| i.to_string()).filter(|m| is_count(m)).collect();
        assert!(all.contains(&"warning: play-phone: 1 image; Google Play needs at least 2 for Phone, 9:16".to_string()), "{all:?}");
        assert!(!all.iter().any(|m| m.contains("play-feature")), "nothing made for the opt-in feature graphic: {all:?}");
        p.export.sizes = vec!["ios-iphone-6.9".into()];
        let one = p.screens[0].clone();
        p.screens = (0..11).map(|i| Screen { id: format!("s{i}"), ..one.clone() }).collect();
        let all: Vec<String> = p.validate(None).into_iter().map(|i| i.to_string()).filter(|m| is_count(m)).collect();
        assert_eq!(all.len(), 1, "{all:?}");
        assert!(all[0].starts_with("warning: ios-iphone-6.9: 11 images; the App Store takes at most 10"), "{all:?}");
        p.screens.truncate(10);
        assert!(!messages(&p).iter().chain(p.validate(None).iter().map(|i| i.to_string()).collect::<Vec<_>>().iter()).any(|m| is_count(m)));
    }

    #[test]
    fn json_round_trips() {
        let p = sample();
        let again = Project::from_json(&p.to_json()).unwrap();
        assert_eq!(p, again);
        assert!(p.to_json().ends_with("}\n"));
    }

    #[test]
    fn minimal_project_uses_defaults() {
        let p = Project::from_json(r#"{"schema":1,"name":"x","screens":[{"id":"a","screenshot":"a.png"}]}"#).unwrap();
        assert_eq!(p.template, Template::default());
        assert_eq!(p.default_locale, "en");
        assert_eq!(p.export_locales(), ["en"]);
    }

    #[test]
    fn newer_schema_is_refused_with_a_clear_error() {
        let e = Project::from_json(r#"{"schema":2,"name":"x","screens":[]}"#).unwrap_err();
        assert!(matches!(e, Error::Schema { found: 2, .. }), "{e}");
        assert!(e.to_string().contains("upgrade Shotsmith"));
    }

    #[test]
    fn missing_schema_is_an_error() {
        assert!(Project::from_json(r#"{"name":"x","screens":[]}"#).is_err());
        assert!(Project::from_json(r#"{"schema":0,"name":"x","screens":[]}"#).is_err());
    }

    #[test]
    fn unknown_fields_are_rejected() {
        let e = Project::from_json(r#"{"schema":1,"name":"x","screens":[],"colour":"red"}"#).unwrap_err();
        assert!(e.to_string().contains("colour"), "{e}");
    }

    #[test]
    fn localized_strings_fall_back_to_default_locale() {
        let l: Localized = serde_json::from_str(r#"{"en":"Hi","de":"Hallo"}"#).unwrap();
        assert_eq!(l.get("de", "en"), Some("Hallo"));
        assert_eq!(l.get("fr", "en"), Some("Hi"));
        assert!(!l.has("fr"));
        let all: Localized = serde_json::from_str(r#""Same""#).unwrap();
        assert_eq!(all.get("fr", "en"), Some("Same"));
    }

    #[test]
    fn screenshot_resolution_prefers_id_then_class_then_default() {
        let r: ScreenshotRef = serde_json::from_str(r#"{"phone":"p.png","ios-ipad-13":"ipad.png","default":"d.png"}"#).unwrap();
        assert_eq!(r.resolve(sizes::find("ios-iphone-6.9").unwrap()), Some("p.png"));
        assert_eq!(r.resolve(sizes::find("ios-ipad-13").unwrap()), Some("ipad.png"));
        assert_eq!(r.resolve(sizes::find("play-tablet-7").unwrap()), Some("d.png"));
        let none: ScreenshotRef = serde_json::from_str(r#"{"phone":"p.png"}"#).unwrap();
        assert_eq!(none.resolve(sizes::find("play-feature").unwrap()), None);
    }

    #[test]
    fn opt_in_sizes_need_the_screen_to_name_them() {
        let mut s = sample().screens.remove(0);
        let feature = sizes::find("play-feature").unwrap();
        let phone = sizes::find("play-phone").unwrap();
        assert!(s.applies_to(phone) && !s.applies_to(feature));
        s.sizes = Some(vec!["play-feature".into()]);
        assert!(s.applies_to(feature) && !s.applies_to(phone));
        s.sizes = Some(vec!["wide".into(), "phone".into()]);
        assert!(s.applies_to(feature) && s.applies_to(phone));
    }

    #[test]
    fn radial_backgrounds_round_trip_and_validate() {
        let p = Project::from_json(
            r##"{"schema":1,"name":"x","template":{"background":{"type":"radial","stops":[{"at":0,"color":"#ffffff"},{"at":1,"color":"#000000"}]},
            "headline":{"weight":800,"size":84,"color":"#ffffff","line_height":1.1},"subtitle":{"weight":600,"size":40,"color":"#ffffff","line_height":1.3},
            "text":{"margin_y":120,"margin_x":70,"gap":26,"side_width":0.46},"shot":{"padding":90,"radius":70,"shadow":{"dx":0,"dy":30,"blur":80,"color":"#00000066"},"scale":1}},
            "screens":[{"id":"a","screenshot":"a.png","headline":"Hi"}]}"##,
        )
        .unwrap();
        let Background::Radial { center_x, center_y, radius, .. } = &p.template.background else { panic!("{:?}", p.template.background) };
        assert_eq!((*center_x, *center_y, *radius), (0.5, 0.5, 0.6));
        assert!(messages(&p).is_empty(), "{:?}", messages(&p));
        let mut bad = p.clone();
        bad.template.background = Background::Radial { center_x: 0.5, center_y: 9.0, radius: 0.0, stops: vec![] };
        let m = messages(&bad).join("\n");
        assert!(m.contains("center_x and center_y") && m.contains("radius must be") && m.contains("two stops"), "{m}");
    }

    #[test]
    fn frames_round_trip_and_image_frames_need_a_path_and_screen() {
        let mut p = sample();
        assert!(!p.to_json().contains("frame"), "no frame, nothing written");
        p.template.shot.frame = Frame { kind: FrameKind::Phone, cutout: Cutout::Pill, ..Frame::default() };
        let json = p.to_json();
        assert!(json.contains("\"type\": \"phone\"") && json.contains("\"cutout\": \"pill\"") && !json.contains("bezel_color"), "{json}");
        assert_eq!(Project::from_json(&json).unwrap(), p);
        p.template.shot.frame = Frame { kind: FrameKind::Image, bezel: 9.0, ..Frame::default() };
        let m = messages(&p).join("\n");
        assert!(m.contains("needs a \"path\"") && m.contains("needs a \"screen\"") && m.contains("bezel must be"), "{m}");
        p.template.shot.frame = Frame {
            kind: FrameKind::Image,
            path: Some("frames/f.png".into()),
            screen: Some(FrameScreen { x: 1.0, y: 1.0, w: 10.0, h: 20.0, radius: 2.0 }),
            ..Frame::default()
        };
        assert!(messages(&p).is_empty(), "{:?}", messages(&p));
        assert!(p.asset_paths().contains(&"frames/f.png"));
        let o = ShotOverride { frame: Some(Frame::default()), ..Default::default() };
        assert_eq!(p.template.shot.with_override(&o).frame, Frame::default(), "an override replaces the whole frame");
    }

    #[test]
    fn groups_round_trip_and_hold_at_most_two_screenshots() {
        let mut p = sample();
        assert!(!p.to_json().contains("group") && !p.to_json().contains("arrangement"));
        p.screens[0].group = vec![ScreenshotRef::Path("assets/a.png".into())];
        p.template.shot.arrangement = Arrangement::Fan;
        let json = p.to_json();
        assert!(json.contains("\"group\": [") && json.contains("\"arrangement\": \"fan\""), "{json}");
        assert_eq!(Project::from_json(&json).unwrap(), p);
        assert!(p.asset_paths().contains(&"assets/a.png"));
        assert!(messages(&p).is_empty(), "{:?}", messages(&p));
        p.screens[0].group = vec![ScreenshotRef::Path("assets/a.png".into()); 3];
        assert!(messages(&p).join("\n").contains("at most 2"));
        p.screens[0].group = vec![ScreenshotRef::Path("../a.png".into())];
        assert!(!messages(&p).is_empty());
        let o = ShotOverride { arrangement: Some(Arrangement::Row), ..Default::default() };
        assert_eq!(p.template.shot.with_override(&o).arrangement, Arrangement::Row);
    }

    #[test]
    fn a_good_project_validates_cleanly() {
        assert_eq!(messages(&sample()), Vec::<String>::new());
    }

    #[test]
    fn validation_catches_bad_ids_duplicates_and_empty_projects() {
        let mut p = sample();
        p.screens.push(p.screens[0].clone());
        p.screens[0].id = "Bad Id".into();
        p.screens[1].id = "Bad Id".into();
        let m = messages(&p).join("\n");
        assert!(m.contains("must be lowercase"), "{m}");
        assert!(m.contains("duplicate screen id"), "{m}");
        p.screens.clear();
        assert!(messages(&p).join("\n").contains("no screens"));
    }

    #[test]
    fn validation_rejects_paths_that_escape_the_project() {
        for bad in ["../x.png", "/etc/passwd", "a/../../x.png", "C:\\x.png", "\\x.png", ""] {
            assert!(check_asset_path(bad).is_err(), "{bad}");
        }
        for good in ["a.png", "assets/a.png", "assets/sub/a b.png"] {
            assert!(check_asset_path(good).is_ok(), "{good}");
        }
        let mut p = sample();
        p.screens[0].screenshot = ScreenshotRef::Path("../secret.png".into());
        assert!(messages(&p).join("\n").contains("inside the project"));
    }

    #[test]
    fn validation_checks_ranges_and_gradients() {
        let mut p = sample();
        p.template.headline.size = 0.0;
        p.template.shot.scale = 0.0;
        p.template.background = Background::Linear { angle: 0.0, stops: vec![Stop { at: 0.0, color: Color::BLACK }] };
        let m = messages(&p).join("\n");
        assert!(m.contains("headline.size"), "{m}");
        assert!(m.contains("shot.scale"), "{m}");
        assert!(m.contains("at least two stops"), "{m}");
    }

    #[test]
    fn validation_warns_about_missing_translations_and_unknown_locales() {
        let mut p = sample();
        p.locales = vec!["en".into(), "de".into()];
        p.screens[0].headline = Localized::ByLocale([("en".to_string(), "Hi".to_string()), ("fr".to_string(), "Salut".to_string())].into());
        let m = messages(&p).join("\n");
        assert!(m.contains("headline has no \"de\" text"), "{m}");
        assert!(m.contains("\"fr\", which is not in locales"), "{m}");
    }

    #[test]
    fn locales_must_include_the_default_locale() {
        let mut p = sample();
        p.locales = vec!["de".into()];
        assert!(messages(&p).join("\n").contains("must include the default locale"));
    }

    #[test]
    fn validation_checks_asset_files_exist() {
        let dir = tempfile::tempdir().unwrap();
        let p = sample();
        let m: Vec<_> = p.validate(Some(dir.path())).into_iter().map(|i| i.to_string()).collect();
        assert!(m.iter().any(|s| s.contains("not found")), "{m:?}");
        std::fs::create_dir_all(dir.path().join("assets")).unwrap();
        std::fs::write(dir.path().join("assets/home.png"), b"x").unwrap();
        assert!(p.validate(Some(dir.path())).iter().all(|i| is_count(&i.message)));
    }

    #[test]
    fn screenshot_gaps_warn() {
        let mut p = sample();
        p.screens[0].screenshot = ScreenshotRef::ByClass([("phone".to_string(), "p.png".to_string())].into());
        let m = messages(&p).join("\n");
        assert!(m.contains("no screenshot for size ios-ipad-13"), "{m}");
    }

    #[test]
    fn shot_override_merges_field_by_field() {
        let base = Template::default().shot;
        let o = ShotOverride { rotation: Some(-8.0), radius: Some(10.0), ..Default::default() };
        let m = base.with_override(&o);
        assert_eq!(m.rotation, -8.0);
        assert_eq!(m.radius, 10.0);
        assert_eq!(m.padding, base.padding);
    }

    #[test]
    fn load_and_save_round_trip_through_a_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(PROJECT_FILE);
        let p = sample();
        p.save(&path).unwrap();
        let (loaded, base) = Project::load(&path).unwrap();
        assert_eq!(loaded, p);
        assert_eq!(base, dir.path());
        let e = Project::load(&dir.path().join("missing.json")).unwrap_err();
        assert!(matches!(e, Error::Io { .. }));
    }
}
