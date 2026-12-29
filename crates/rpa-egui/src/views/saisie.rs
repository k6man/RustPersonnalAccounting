//! Vue egui : Saisie.

use egui::{Ui, RichText};

use rpa_app::viewmodel::UiData;

/// Rend le formulaire de saisie egui.
pub fn render(ui: &mut Ui, ui_data: Option<&UiData>) {
    ui.heading("Saisie");
    ui.separator();

    ui.label(RichText::new("Nouvelle transaction").strong());
    ui.add_space(8.0);

    // Date
    ui.horizontal(|ui| {
        ui.label("Date :");
        ui.text_edit_singleline(&mut String::from("2026-01-15"));
    });

    // Libellé
    ui.horizontal(|ui| {
        ui.label("Libellé :");
        ui.text_edit_singleline(&mut String::new());
    });

    ui.add_space(8.0);

    // Postings
    ui.label(RichText::new("Postings").strong());
    ui.separator();

    // Autocomplétion des comptes
    if let Some(data) = ui_data {
        ui.label(format!("{} comptes disponibles", data.comptes.len()));
        ui.label(format!("{} tiers connus", data.payees.len()));
    }

    ui.add_space(8.0);

    // Bouton sauvegarde
    if ui.button("Sauvegarder").clicked() {
        ui.label("Sauvegarde à implémenter...");
    }
}
