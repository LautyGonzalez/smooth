//! Local-only chat preview. Its contents live in the shell state, never in
//! configuration, notifications, the clipboard, a URL or a transport queue.
use crate::state::{Act, Field};
use crate::ui::{g, Role, Ui};
use smooth_core::color::Color;
use smooth_core::date::minutes;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use std::collections::VecDeque;

const CAPACITY: usize = 32;
const FONT: f32 = 13.5;

struct Message {
    id: u64,
    at: i64,
    text: String,
}

#[derive(Default)]
pub struct Preview {
    serial: u64,
    messages: VecDeque<Message>,
}

impl Preview {
    pub fn add(&mut self, text: &str, at: i64) -> bool {
        let text = text.trim();
        if text.is_empty() {
            return false;
        }
        self.serial = self.serial.wrapping_add(1);
        if self.messages.len() == CAPACITY {
            self.messages.pop_front();
        }
        self.messages.push_back(Message { id: self.serial, at, text: text.to_owned() });
        true
    }

    pub fn message(&self, id: u64) -> Option<&str> {
        self.messages.iter().find(|m| m.id == id).map(|m| m.text.as_str())
    }

    pub fn clear(&mut self) {
        // Keep the serial so old accessibility actions cannot select new text.
        self.messages.clear();
    }
}

/// A small face drawn in the same accent as the rest of the pill.
fn avatar(ui: &Ui, x: f32, y: f32, radius: f32) {
    let c = ui.c;
    let disk = rect(x - radius, y - radius, radius * 2.0, radius * 2.0);
    ui.p.fill_gradient(disk, radius, &[(0.0, c.accent.mix(Color::WHITE, 0.22)), (1.0, c.accent)], false);
    for offset in [-0.29, 0.29] {
        ui.p.fill(rect(x + (offset - 0.085) * radius, y - radius * 0.23, radius * 0.17, radius * 0.5), radius * 0.085, c.on_accent);
    }
}

pub fn draw(ui: &mut Ui, mut area: Rect) {
    let c = ui.c;
    let preview = &ui.st.bit;
    let empty = preview.messages.is_empty();
    let draft = ui.st.draft(Field::Bit);
    let mut head = area.cut_top(34.0);
    let clear = head.cut_right(34.0);
    if !empty || !draft.is_empty() {
        ui.icon_button(clear, g::DELETE, tr("Clear preview and draft"), Act::ClearBit).tip = Some(tr("Clear preview and draft").into());
    }
    ui.p.icon(g::LOCK, head.cut_left(24.0), 12.5, c.dim);
    ui.text(tr("Local preview · Nothing is sent to ChatGPT"), head, 12.0, 400, c.dim);

    let mut bar = area.cut_bottom(48.0);
    let on = ui.st.field == Some(Field::Bit);
    ui.p.fill(bar, 22.0, if on { c.raised } else { c.well });
    ui.p.stroke(bar, 22.0, 1.0, if on { c.accent.alpha(0.55) } else { c.line });
    let submit = bar.cut_right(48.0).center(36.0, 36.0);
    let hint = tr("Message Bit");
    let field = ui.spot(bar, hint, 20.0, Act::Field(Field::Bit));
    field.role = Role::Field;
    field.glow = None;
    field.detail = tr("Local preview · Nothing is sent to ChatGPT").into();
    bar.cut_left(17.0);
    bar.cut_right(4.0);
    ui.edit(bar, Field::Bit, hint, 14.0);
    let ready = !draft.trim().is_empty();
    ui.p.circle(submit.cx(), submit.cy(), 18.0, if ready { c.accent } else { c.track });
    ui.p.icon('\u{E74A}', submit, 16.0, if ready { c.on_accent } else { c.dim });
    if ready {
        ui.spot(submit, tr("Add to preview"), 18.0, Act::Submit(Field::Bit)).tip = Some(tr("Add to preview").into());
    }

    area.cut_bottom(10.0);
    if area.h < 1.0 || area.w < 1.0 {
        return;
    }
    if empty {
        let x = area.cx();
        let y = area.cy() - 27.0;
        if area.h > 156.0 {
            ui.p.circle(x, y, 45.0, c.accent.alpha(0.055));
            ui.p.circle(x, y, 36.0, c.accent.alpha(0.12));
            avatar(ui, x, y, 28.0);
        }
        if area.h > 94.0 {
            let top = if area.h > 156.0 { y + 55.0 } else { area.cy() - 23.0 };
            ui.center(tr("What’s on your mind?"), rect(area.x, top, area.w, 26.0), 18.5, 600, c.text);
            ui.center(tr("Type below and press Enter to try it"), rect(area.x, top + 29.0, area.w, 20.0), 12.5, 400, c.dim);
        }
    } else {
        let total = transcript(ui, area.w, false);
        ui.out.body = Some((area, total));
        ui.out.follow_end = Some(preview.serial);
    }
}

pub fn body(ui: &mut Ui) {
    transcript(ui, ui.p.area().w, true);
}

/// Two passes use the same measurements for the scroll range and wrapped bubbles.
fn transcript(ui: &mut Ui, width: f32, paint: bool) -> f32 {
    let c = ui.c;
    let max = (width * 0.8 - 26.0).max(1.0);
    let mut y = 8.0;
    let sample = tr("This is how a reply would look.");
    let w = (ui.p.measure(sample, FONT, 400).ceil() + 3.0).min(max);
    let h = ui.p.height(sample, FONT, 400, w).ceil();
    if paint {
        avatar(ui, 17.0, y + 17.0, 16.0);
        ui.text(tr("Bit · Example"), rect(42.0, y, width - 44.0, 18.0), 12.0, 600, c.dim);
        let bubble = rect(42.0, y + 23.0, w + 26.0, h + 20.0);
        ui.p.fill(bubble, 16.0, c.card);
        ui.para(sample, bubble.inset(13.0, 10.0), FONT, c.text);
    }
    y += h + 61.0;
    for m in &ui.st.bit.messages {
        let w = (ui.p.measure(&m.text, FONT, 400).ceil() + 3.0).min(max);
        let h = ui.p.height(&m.text, FONT, 400, w).ceil();
        let bubble = rect(width - w - 34.0, y, w + 26.0, h + 20.0);
        if paint {
            if ui.p.sees(bubble) {
                ui.p.fill(bubble, 16.0, c.accent);
                ui.para(&m.text, bubble.inset(13.0, 10.0), FONT, c.on_accent);
            }
            let time = ui.st.clock(minutes(m.at));
            ui.right(&time, rect(0.0, bubble.bottom() + 2.0, width - 13.0, 16.0), 11.0, 400, c.dim);
            let label = if ui.st.draft(Field::Bit).is_empty() { tr("Reuse as draft") } else { tr("Finish your draft first") };
            let spot = ui.spot(bubble, label, 16.0, Act::ReuseBit(m.id));
            spot.tip = Some(label.into());
            spot.detail = m.text.clone();
        }
        y = bubble.bottom() + 28.0;
    }
    y
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_previews_are_ignored_and_unicode_is_preserved() {
        let mut preview = Preview::default();
        assert!(!preview.add("   \t", 0));
        assert!(preview.add("  ¡Hola! 🌊  ", 5));
        assert_eq!(preview.message(1), Some("¡Hola! 🌊"));
        assert_eq!(preview.messages.len(), 1);
        assert_eq!(preview.messages[0].at, 5);
    }

    #[test]
    fn bounded_previews_and_clear_invalidate_old_actions() {
        let mut preview = Preview::default();
        for i in 0..=CAPACITY {
            preview.add(&i.to_string(), 5);
        }
        assert_eq!(preview.message(1), None);
        assert_eq!(preview.messages.len(), CAPACITY);
        let previous = preview.serial;
        preview.clear();
        assert!(preview.messages.is_empty());
        preview.add("Next", 6);
        assert_eq!(preview.message(previous), None);
        assert_eq!(preview.message(previous + 1), Some("Next"));
    }
}
