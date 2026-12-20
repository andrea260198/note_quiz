//! Draws the staff with the clef and the current note.

use eframe::egui::{self, Color32, FontFamily, FontId, Pos2, Sense, Stroke, Vec2};

use crate::notes::{Clef, Note};

/// Name of the font family holding the music symbols (loaded in `install_music_font`).
pub const MUSIC_FONT: &str = "music";
const MUSIC_FONT_PATH: &str = "/System/Library/Fonts/Apple Symbols.ttf";
/// Line spaces visible vertically: 4 for the staff + margin for ledger lines.
const VISIBLE_SPACES: f32 = 11.0;

/// Registers Apple Symbols (which has the clef glyphs). Returns false if unavailable.
pub fn install_music_font(ctx: &egui::Context) -> bool {
    let Ok(bytes) = std::fs::read(MUSIC_FONT_PATH) else {
        return false;
    };
    let mut fonts = egui::FontDefinitions::default();
    fonts
        .font_data
        .insert(MUSIC_FONT.into(), std::sync::Arc::new(egui::FontData::from_owned(bytes)));
    fonts
        .families
        .insert(FontFamily::Name(MUSIC_FONT.into()), vec![MUSIC_FONT.into()]);
    ctx.set_fonts(fonts);
    true
}

fn clef_glyph(clef: Clef) -> &'static str {
    match clef {
        Clef::Treble => "\u{1d11e}",
        Clef::Bass => "\u{1d122}",
    }
}

pub fn show(ui: &mut egui::Ui, note: Option<Note>, note_color: Color32, has_music_font: bool) {
    let size = Vec2::new(ui.available_width(), ui.available_height().max(260.0));
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, Color32::WHITE);

    let s = (rect.height() / VISIBLE_SPACES).min(rect.width() / 22.0);
    let y_for_step = |step: i32| rect.center().y - (step - 4) as f32 * s / 2.0;
    let staff_width = s * 16.0;
    let left = rect.center().x - staff_width / 2.0;
    let right = left + staff_width;

    let line_stroke = Stroke::new((s * 0.08).max(1.0), Color32::BLACK);
    for step in (0..9).step_by(2) {
        let y = y_for_step(step);
        painter.line_segment([Pos2::new(left, y), Pos2::new(right, y)], line_stroke);
    }

    let Some(note) = note else { return };

    // Clef: the treble clef's curl wraps the second line (G); the bass clef's two
    // dots enclose the fourth line (F).
    if has_music_font {
        let (px, anchor_y) = match note.clef {
            Clef::Treble => (s * 9.0, y_for_step(2) + s * 1.8),
            Clef::Bass => (s * 4.6, y_for_step(6) + s * 2.07),
        };
        // `anchor_y` is the text baseline (as in the Qt version): shift the galley
        // so that its first glyph's baseline lands there.
        let galley = painter.layout_no_wrap(
            clef_glyph(note.clef).to_string(),
            FontId::new(px, FontFamily::Name(MUSIC_FONT.into())),
            Color32::BLACK,
        );
        let baseline = galley
            .rows
            .first()
            .and_then(|r| r.glyphs.first().map(|g| r.pos.y + g.pos.y))
            .unwrap_or(0.0);
        painter.galley(Pos2::new(left + s * 0.4, anchor_y - baseline), galley, Color32::BLACK);
    } else {
        let label = if note.clef == Clef::Treble { "Sol" } else { "Fa" };
        painter.text(
            Pos2::new(left + s * 0.4, y_for_step(4)),
            egui::Align2::LEFT_CENTER,
            label,
            FontId::proportional(s * 1.5),
            Color32::BLACK,
        );
    }

    let x = left + staff_width * 0.62;
    let y = y_for_step(note.step);
    let head_w = s * 1.3;
    let head_h = s * 0.95;

    // Ledger lines (on the even steps outside 0..=8).
    let ledger_half = head_w * 0.95;
    let below = (note.step..=-2).rev().filter(|l| l % 2 == 0);
    let above = (10..=note.step).filter(|l| l % 2 == 0);
    for ledger in below.chain(above) {
        let ly = y_for_step(ledger);
        painter.line_segment(
            [Pos2::new(x - ledger_half, ly), Pos2::new(x + ledger_half, ly)],
            line_stroke,
        );
    }

    // Stem: down on the left from the middle line up, otherwise up on the right.
    let stem_stroke = Stroke::new((s * 0.11).max(1.2), note_color);
    let stem_len = s * 3.5;
    if note.step >= 4 {
        let sx = x - head_w / 2.0 + s * 0.06;
        painter.line_segment([Pos2::new(sx, y), Pos2::new(sx, y + stem_len)], stem_stroke);
    } else {
        let sx = x + head_w / 2.0 - s * 0.06;
        painter.line_segment([Pos2::new(sx, y), Pos2::new(sx, y - stem_len)], stem_stroke);
    }

    // Note head: an ellipse tilted by 20 degrees (counter-clockwise on screen).
    let angle = 20f32.to_radians();
    let (sin, cos) = angle.sin_cos();
    let points: Vec<Pos2> = (0..48)
        .map(|i| {
            let t = i as f32 / 48.0 * std::f32::consts::TAU;
            let (px, py) = (t.cos() * head_w / 2.0, t.sin() * head_h / 2.0);
            Pos2::new(x + px * cos + py * sin, y - px * sin + py * cos)
        })
        .collect();
    painter.add(egui::Shape::convex_polygon(points, note_color, Stroke::NONE));
}
