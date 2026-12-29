//! Vue egui : Graphiques.

use egui::{RichText, Ui};

use rpa_app::viewmodel::UiData;

/// Rend les graphiques egui.
pub fn render(ui: &mut Ui, ui_data: Option<&UiData>) {
    ui.heading("Graphiques");
    ui.separator();

    if let Some(data) = ui_data {
        let g = &data.graphiques;
        ui.group(|ui| {
            ui.label(RichText::new("Graphiques interactifs").strong());
            ui.label(format!("Année {} (mois {})", g.annee, g.mois));
            ui.label(format!(
                "{} segments de répartition annuelle",
                g.repartition_annee.len()
            ));
            ui.label(format!(
                "{} segments de répartition mensuelle",
                g.repartition_mois.len()
            ));
        });
        ui.label("Graphiques interactifs : à implémenter avec egui_plot.");
    } else {
        ui.label("Aucune donnée graphique disponible.");
    }
}
