mod app;
mod history;
mod notes;
mod scoring;
mod staff;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default().with_inner_size([760.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Note Quiz",
        options,
        Box::new(|cc| Ok(Box::new(app::NoteQuizApp::new(cc)))),
    )
}
