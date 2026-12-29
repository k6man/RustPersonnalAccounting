//! Vue egui : Rapports.

use egui::{RichText, Ui};

use rpa_app::viewmodel::UiData;

/// Rend les rapports egui.
pub fn render(ui: &mut Ui, ui_data: Option<&UiData>) {
    ui.heading("Rapports");
    ui.separator();

    if let Some(data) = ui_data {
        let r = &data.rapports;
        ui.group(|ui| {
            ui.label(RichText::new("Rapports analytiques").strong());
            ui.label(format!("Année : {}", r.annee));
            ui.label(format!(
                "{} catégories de dépenses",
                r.depenses_categories.len()
            ));
            let total_depenses: rust_decimal::Decimal = r.depenses_mois.iter().copied().sum();
            let total_revenus: rust_decimal::Decimal = r.revenus_mois.iter().copied().sum();
            ui.label(format!(
                "Dépenses totales : {} €",
                total_depenses.round_dp(2)
            ));
            ui.label(format!("Revenus totaux : {} €", total_revenus.round_dp(2)));
        });
    } else {
        ui.label("Aucune donnée de rapport disponible.");
    }
}
