//! Vue egui : Git.

use egui::{Ui, RichText};

/// Rend le panneau Git egui.
pub fn render(ui: &mut Ui) {
    ui.heading("Git");
    ui.separator();

    ui.group(|ui| {
        ui.label(RichText::new("Statut Git").strong());
        ui.label("Fichiers modifiés : à implémenter");
        ui.label("Fichiers non trackés : à implémenter");
    });

    ui.add_space(8.0);

    ui.horizontal(|ui| {
        ui.text_edit_singleline(&mut String::from("ledger: 2026-01 — saisie"));
        if ui.button("Committer").clicked() {
            ui.label("Commit à implémenter...");
        }
    });
}
