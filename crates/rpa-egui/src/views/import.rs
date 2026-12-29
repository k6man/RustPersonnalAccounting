//! Vue egui : Import.

use egui::Ui;

/// Rend l'interface d'import egui.
pub fn render(ui: &mut Ui) {
    ui.heading("Import");
    ui.label("Import de relevé bancaire à implémenter.");
}
