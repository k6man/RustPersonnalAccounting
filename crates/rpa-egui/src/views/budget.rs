//! Vue egui : Budget.

use egui::{RichText, Ui};

use rpa_app::viewmodel::UiData;

/// Rend la grille budgétaire egui.
pub fn render(ui: &mut Ui, ui_data: Option<&UiData>) {
    ui.heading("Budget");
    ui.separator();

    if let Some(data) = ui_data {
        ui.label(format!("{} années budgétées", data.grilles.len()));
        ui.separator();

        for (annee, grille) in &data.grilles {
            ui.group(|ui| {
                ui.label(RichText::new(format!("Année {}", annee)).strong());
                ui.label(format!("{} lignes budgétaires", grille.rows.len()));
            });
            ui.add_space(4.0);
        }
    } else {
        ui.label("Aucune donnée budgétaire disponible.");
    }
}
