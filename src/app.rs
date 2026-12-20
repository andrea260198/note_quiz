//! Main window and game logic.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use eframe::egui::{self, Align, Color32, Layout, RichText, Vec2};
use rand::{SeedableRng, rngs::StdRng};

use crate::history::{
    GameRecord, default_history_path, load_records, rank_of, ranking, save_record,
};
use crate::notes::{NOTE_NAMES, Note, random_note};
use crate::scoring::{AnswerResult, score_answer, summarize};
use crate::staff;

pub const NOTES_PER_GAME: usize = 20;
const FEEDBACK_MS: u64 = 450;
const GREEN: Color32 = Color32::from_rgb(0x2e, 0x9d, 0x4f);
const RED: Color32 = Color32::from_rgb(0xd0, 0x39, 0x3b);
const ACCENT: Color32 = Color32::from_rgb(0x6a, 0x6a, 0xf0);
const BUTTON_BG: Color32 = Color32::from_rgb(0xf4, 0xf4, 0xf8);
const RANKING_SIZE: usize = 10;
const RANKING_COLUMNS: [&str; 5] = ["Pos.", "Punteggio", "Corrette", "Tempo medio", "Data"];

/// Keys: 1-7 or English note names C D E F G A B.
const KEYS: [(egui::Key, usize); 14] = [
    (egui::Key::Num1, 0),
    (egui::Key::Num2, 1),
    (egui::Key::Num3, 2),
    (egui::Key::Num4, 3),
    (egui::Key::Num5, 4),
    (egui::Key::Num6, 5),
    (egui::Key::Num7, 6),
    (egui::Key::C, 0),
    (egui::Key::D, 1),
    (egui::Key::E, 2),
    (egui::Key::F, 3),
    (egui::Key::G, 4),
    (egui::Key::A, 5),
    (egui::Key::B, 6),
];

/// Average time of the correct answers; a dash if there are none.
pub fn format_average_time(average_time: f64, correct: i64) -> String {
    if correct > 0 { format!("{average_time:.2} s") } else { "-".to_string() }
}

struct Feedback {
    text: String,
    color: Color32,
    pressed: usize,
    correct_index: usize,
    was_correct: bool,
}

struct ResultsView {
    score: i64,
    max_score: i64,
    rating: &'static str,
    correct: i64,
    total: i64,
    average: String,
    warnings: Vec<String>,
    new_record: bool,
    position: usize,
    games: usize,
    top: Vec<GameRecord>,
    current: GameRecord,
}

enum Page {
    Game,
    Results(Box<ResultsView>),
}

pub struct NoteQuizApp {
    rng: StdRng,
    history_path: PathBuf,
    has_music_font: bool,
    results: Vec<AnswerResult>,
    note: Option<Note>,
    shown_at: Instant,
    accepting: bool,
    feedback: Option<Feedback>,
    next_at: Option<Instant>,
    page: Page,
}

impl NoteQuizApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let has_music_font = staff::install_music_font(&cc.egui_ctx);
        cc.egui_ctx.set_theme(egui::ThemePreference::Light);
        Self::with(StdRng::from_os_rng(), default_history_path(), has_music_font)
    }

    pub fn with(rng: StdRng, history_path: PathBuf, has_music_font: bool) -> Self {
        let mut app = NoteQuizApp {
            rng,
            history_path,
            has_music_font,
            results: Vec::new(),
            note: None,
            shown_at: Instant::now(),
            accepting: false,
            feedback: None,
            next_at: None,
            page: Page::Game,
        };
        app.start_game();
        app
    }

    pub fn start_game(&mut self) {
        self.results.clear();
        self.note = None;
        self.page = Page::Game;
        self.next_note();
    }

    fn next_note(&mut self) {
        self.next_at = None;
        if self.results.len() >= NOTES_PER_GAME {
            self.show_results();
            return;
        }
        self.note = Some(random_note(&mut self.rng, self.note));
        self.feedback = None;
        self.accepting = true;
        self.shown_at = Instant::now();
    }

    pub fn answer(&mut self, index: usize) {
        let Some(note) = self.note else { return };
        if !self.accepting {
            return;
        }
        let elapsed = self.shown_at.elapsed().as_secs_f64();
        self.accepting = false;

        let correct_index = note.name_index();
        let correct = index == correct_index;
        self.results.push(AnswerResult { correct, elapsed });
        self.feedback = Some(if correct {
            Feedback {
                text: format!("Giusto! +{}  ({elapsed:.2} s)", score_answer(true, elapsed)),
                color: GREEN,
                pressed: index,
                correct_index,
                was_correct: true,
            }
        } else {
            Feedback {
                text: format!("No, era {}", note.name()),
                color: RED,
                pressed: index,
                correct_index,
                was_correct: false,
            }
        });
        let delay = if correct { FEEDBACK_MS } else { FEEDBACK_MS * 2 };
        self.next_at = Some(Instant::now() + Duration::from_millis(delay));
    }

    fn show_results(&mut self) {
        let summary = summarize(&self.results);
        let record = GameRecord::from_summary(&summary, None);
        let mut warnings = Vec::new();
        let records = match save_record(&self.history_path, &record) {
            Ok(saved) => {
                if let Some(backup) = &saved.backup {
                    let name = backup.file_name().map(|n| n.to_string_lossy().into_owned());
                    warnings.push(format!(
                        "Il file dei risultati era danneggiato: copia salvata come {}",
                        name.unwrap_or_default()
                    ));
                }
                saved.records
            }
            Err(err) => {
                warnings.push(format!("Impossibile salvare il risultato: {err}"));
                let mut records = load_records(&self.history_path);
                records.push(record.clone());
                records
            }
        };
        let position = rank_of(&records, &record);
        let mut top = ranking(&records);
        top.truncate(RANKING_SIZE);
        self.page = Page::Results(Box::new(ResultsView {
            score: summary.score,
            max_score: summary.max_score,
            rating: summary.rating(),
            correct: summary.correct,
            total: summary.total,
            average: format_average_time(summary.average_time, summary.correct),
            warnings,
            new_record: position == 1 && records.len() > 1,
            position,
            games: records.len(),
            top,
            current: record,
        }));
    }

    fn handle_keys(&mut self, ctx: &egui::Context) {
        // Ignore auto-repeat from a held key: otherwise it would also answer the next note.
        let pressed: Vec<egui::Key> = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::Key { key, pressed: true, repeat: false, .. } => Some(*key),
                    _ => None,
                })
                .collect()
        });
        for key in pressed {
            match &self.page {
                Page::Game => {
                    if let Some(&(_, index)) = KEYS.iter().find(|(k, _)| *k == key) {
                        self.answer(index);
                    }
                }
                Page::Results(_) => {
                    if matches!(key, egui::Key::Enter | egui::Key::Space) {
                        self.start_game();
                        return;
                    }
                }
            }
        }
    }

    fn game_ui(&mut self, ui: &mut egui::Ui) {
        let current = if self.accepting {
            (self.results.len() + 1).min(NOTES_PER_GAME)
        } else {
            self.results.len()
        };
        let score = summarize(&self.results).score;
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("Nota {}/{NOTES_PER_GAME}", current.max(1))).size(16.0));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(format!("Punteggio: {score}")).size(16.0));
            });
        });

        let note_color = match &self.feedback {
            Some(f) => f.color,
            None => Color32::BLACK,
        };
        let reserved = 110.0;
        let staff_height = (ui.available_height() - reserved).max(260.0);
        ui.allocate_ui(Vec2::new(ui.available_width(), staff_height), |ui| {
            staff::show(ui, self.note, note_color, self.has_music_font);
        });

        let (text, color) = match &self.feedback {
            Some(f) => (f.text.as_str(), f.color),
            None => (" ", Color32::BLACK),
        };
        ui.vertical_centered(|ui| ui.label(RichText::new(text).size(18.0).strong().color(color)));

        let mut clicked = None;
        let spacing = 8.0;
        let width = (ui.available_width() - spacing * 6.0) / 7.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = spacing;
            for (i, name) in NOTE_NAMES.iter().enumerate() {
                let (bg, fg) = match &self.feedback {
                    Some(f) if i == f.correct_index => (GREEN, Color32::WHITE),
                    Some(f) if !f.was_correct && i == f.pressed => (RED, Color32::WHITE),
                    _ => (BUTTON_BG, Color32::from_rgb(0x1d, 0x1d, 0x1f)),
                };
                let button = egui::Button::new(RichText::new(*name).size(20.0).strong().color(fg))
                    .fill(bg)
                    .corner_radius(10.0)
                    .min_size(Vec2::new(width, 52.0));
                let hint = format!("Tasto {} oppure {}", i + 1, "CDEFGAB".as_bytes()[i] as char);
                if ui.add(button).on_hover_text(hint).clicked() {
                    clicked = Some(i);
                }
            }
        });
        if let Some(i) = clicked {
            self.answer(i);
        }
    }

    fn results_ui(&mut self, ui: &mut egui::Ui) {
        let Page::Results(view) = &self.page else { return };
        let mut play_again = false;
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(format!("{} / {}", view.score, view.max_score)).size(40.0).strong());
            ui.label(RichText::new(view.rating).size(17.0));
            ui.label(
                RichText::new(format!(
                    "Note corrette: {}/{}   Tempo medio (risposte corrette): {}",
                    view.correct, view.total, view.average
                ))
                .size(17.0),
            );
            for warning in &view.warnings {
                ui.label(RichText::new(warning).size(17.0).color(RED));
            }
            if view.new_record {
                ui.label(RichText::new("Nuovo record!").size(17.0).strong().color(GREEN));
            }
            let games = if view.games == 1 { "1 partita".to_string() } else { format!("{} partite", view.games) };
            ui.label(RichText::new(format!("Posizione in classifica: {} su {games}", view.position)).size(17.0));
        });
        ui.add_space(8.0);
        ui.label(RichText::new(format!("Classifica (prime {RANKING_SIZE})")).size(16.0).strong());

        egui::ScrollArea::vertical().max_height(ui.available_height() - 60.0).show(ui, |ui| {
            egui::Grid::new("ranking").striped(true).num_columns(5).min_col_width(ui.available_width() / 5.0 - 8.0).show(ui, |ui| {
                for column in RANKING_COLUMNS {
                    ui.label(RichText::new(column).strong());
                }
                ui.end_row();
                for (row, record) in view.top.iter().enumerate() {
                    let when = record
                        .played_at_datetime()
                        .map(|d| d.format("%d/%m/%Y %H:%M").to_string())
                        .unwrap_or_else(|| record.played_at.clone());
                    let values = [
                        (row + 1).to_string(),
                        record.score.to_string(),
                        format!("{}/{}", record.correct, record.total),
                        format_average_time(record.average_time, record.correct),
                        when,
                    ];
                    let is_current = *record == view.current;
                    for value in values {
                        let mut text = RichText::new(value).size(14.0);
                        if is_current {
                            text = text.strong().color(Color32::WHITE).background_color(GREEN);
                        }
                        ui.label(text);
                    }
                    ui.end_row();
                }
            });
        });
        ui.add_space(8.0);
        ui.vertical_centered(|ui| {
            let button = egui::Button::new(RichText::new("Gioca ancora").size(20.0).strong().color(Color32::WHITE))
                .fill(ACCENT)
                .corner_radius(10.0)
                .min_size(Vec2::new(220.0, 48.0));
            if ui.add(button).clicked() {
                play_again = true;
            }
        });
        if play_again {
            self.start_game();
        }
    }
}

impl eframe::App for NoteQuizApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(at) = self.next_at {
            let now = Instant::now();
            if now >= at {
                self.next_note();
            } else {
                ctx.request_repaint_after(at - now);
            }
        }
        self.handle_keys(ctx);

        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(egui::Margin::symmetric(20, 16)))
            .show(ctx, |ui| match self.page {
                Page::Game => self.game_ui(ui),
                Page::Results(_) => self.results_ui(ui),
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> NoteQuizApp {
        let path = std::env::temp_dir().join(format!("note-quiz-app-test-{}.json", std::process::id()));
        NoteQuizApp::with(StdRng::seed_from_u64(0), path, false)
    }

    #[test]
    fn answers_are_ignored_while_showing_feedback() {
        let mut app = app();
        app.answer(0);
        assert_eq!(app.results.len(), 1);
        app.answer(0);
        assert_eq!(app.results.len(), 1);
    }

    #[test]
    fn full_game_reaches_results() {
        let mut app = app();
        for _ in 0..NOTES_PER_GAME {
            app.answer(0);
            app.next_note();
        }
        assert!(matches!(app.page, Page::Results(_)));
        let _ = std::fs::remove_file(&app.history_path);
    }

    #[test]
    fn average_time_dash_without_correct_answers() {
        assert_eq!(format_average_time(0.0, 0), "-");
        assert_eq!(format_average_time(1.234, 3), "1.23 s");
    }
}
