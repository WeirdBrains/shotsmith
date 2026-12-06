//! Picking a removable item so Delete or Backspace removes it, the same as its Remove button.
//!
//! Every list with a Remove button (screens, gradient stops, per-class screenshots, group screenshots,
//! badges, locales and fonts) draws its rows through [`Picker::item`]. A click anywhere in a row picks it
//! (highlighted); a click outside every row clears the pick. Delete or Backspace then sets the row's
//! remove flag, so the key and the button share one code path, and the removal is one undo step like
//! any other edit. The keys are ignored while a text field has keyboard focus or a modal is open.

use egui::{Key, Modifiers, Rect, Ui};

/// A removable item that Delete or Backspace acts on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pick {
    /// The current screen (a click in the thumbnail strip).
    Screen,
    /// A background gradient stop, by index.
    Stop(usize),
    /// A per-size-class screenshot of the current screen, by class (`phone`, `tablet`, `wide`).
    ScreenshotClass(String),
    /// A group screenshot of the current screen, by index.
    Group(usize),
    /// A badge of the current screen, by index.
    Badge(usize),
    /// A locale other than the default.
    Locale(String),
    /// A project font file, by index.
    Font(usize),
}

/// The picked item and this frame's Delete or Backspace press.
#[derive(Debug, Default)]
pub struct Picker {
    /// The picked item, if any.
    pub picked: Option<Pick>,
    /// Delete or Backspace was pressed this frame with an item picked.
    pub delete: bool,
    claimed: bool,
}

impl Picker {
    /// Starts a frame: reads Delete or Backspace (consumed, so nothing else sees it) unless the user is
    /// typing or nothing is picked.
    pub fn begin(&mut self, ctx: &egui::Context, blocked: bool) {
        self.claimed = false;
        self.delete = false;
        if self.picked.is_some() && !blocked && !ctx.egui_wants_keyboard_input() {
            self.delete = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Delete) || i.consume_key(Modifiers::NONE, Key::Backspace));
        }
    }

    /// Ends a frame: a click that no row claimed clears the pick.
    pub fn end(&mut self, ctx: &egui::Context) {
        if !self.claimed && ctx.input(|i| i.pointer.primary_clicked()) {
            self.picked = None;
        }
        self.delete = false;
    }

    /// Draws one removable item with `add` and returns true when Delete or Backspace removes it this frame.
    /// A click inside the item picks it; the picked item gets the selection background.
    pub fn item(&mut self, ui: &mut Ui, pick: Pick, add: impl FnOnce(&mut Ui)) -> bool {
        let bg = ui.painter().add(egui::Shape::Noop);
        let top = ui.cursor().top();
        add(ui);
        let bottom = (ui.cursor().top() - ui.spacing().item_spacing.y * 0.5).max(top);
        let rect = Rect::from_x_y_ranges(ui.max_rect().x_range(), top..=bottom);
        self.claim(ui, rect, pick.clone());
        if self.picked.as_ref() == Some(&pick) {
            let fill = ui.visuals().selection.bg_fill.gamma_multiply(0.35);
            ui.painter().set(bg, egui::Shape::rect_filled(rect.expand2(egui::vec2(2.0, 1.0)), 3.0, fill));
            self.delete
        } else {
            false
        }
    }

    /// Picks `pick` when this frame's click lands in `rect` (on this ui's layer).
    pub fn claim(&mut self, ui: &Ui, rect: Rect, pick: Pick) {
        if ui.input(|i| i.pointer.primary_clicked()) && ui.rect_contains_pointer(rect) {
            self.picked = Some(pick);
            self.claimed = true;
        }
    }

    /// Forgets the pick after its item was removed, so the next item does not inherit it.
    pub fn removed(&mut self) {
        self.picked = None;
        self.delete = false;
    }

    /// True when `pick` is picked.
    pub fn is(&self, pick: &Pick) -> bool {
        self.picked.as_ref() == Some(pick)
    }
}
