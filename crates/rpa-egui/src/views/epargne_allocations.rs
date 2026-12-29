//! Vue egui : Épargne / Allocations.

use egui::{RichText, Ui};

use rpa_app::viewmodel::UiData;

/// Rend la vue épargne egui.
pub fn render(ui: &mut Ui, ui_data: Option<&UiData>) {
    ui.heading("Épargne / Allocations");
    ui.separator();

    if let Some(data) = ui_data {
        if let Some(ref alloc) = data.allocations {
            ui.group(|ui| {
                ui.label(RichText::new("Allocations d'épargne").strong());
                ui.label(format!("Disponible : {} €", alloc.disponible.round_dp(2)));
                ui.label(format!("Bloquée : {} €", alloc.bloquee.round_dp(2)));
                ui.label(format!(
                    "Total alloué : {} €",
                    alloc.total_alloue().round_dp(2)
                ));
                ui.label(format!("Non alloué : {} €", alloc.non_alloue().round_dp(2)));
            });

            if !alloc.enveloppes.is_empty() {
                ui.add_space(8.0);
                ui.label(RichText::new("Enveloppes").strong());
                for (nom, montant) in &alloc.enveloppes {
                    ui.label(format!("  {} : {} €", nom, montant.round_dp(2)));
                }
            }
        } else {
            ui.label("Aucune allocation d'épargne définie.");
        }
    } else {
        ui.label("Données d'épargne en cours de chargement...");
    }
}
