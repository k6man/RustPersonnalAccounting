//! Vue egui : Journal.

use egui::Ui;

/// Rend le journal egui.
pub fn render(ui: &mut Ui) {
    ui.heading("Journal");
    ui.label("Liste des transactions à implémenter.");
    ui.label("Filtre : à implémenter.");
}
