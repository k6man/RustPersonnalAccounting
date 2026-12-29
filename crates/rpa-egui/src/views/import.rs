//! Vue egui : Import.

use egui::{Ui, RichText};

/// Rend l'interface d'import egui.
pub fn render(ui: &mut Ui) {
    ui.heading("Import");
    ui.separator();

    ui.group(|ui| {
        ui.label(RichText::new("Import de relevé bancaire").strong());
        ui.label("Sélection du fichier : à implémenter");
        ui.label("Profil d'import : à implémenter");
    });

    ui.add_space(8.0);

    if ui.button("Importer").clicked() {
        ui.label("Import à implémenter...");
    }
}
