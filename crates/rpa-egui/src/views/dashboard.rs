//! Vue egui : Tableau de bord.

use egui::Ui;

use rpa_app::viewmodel::DashboardData;

/// Rend le tableau de bord egui.
pub fn render(ui: &mut Ui, data: Option<&DashboardData>) {
    ui.heading("Tableau de bord");

    if let Some(d) = data {
        ui.label(format!("Patrimoine net : {}", d.patrimoine_net));
        ui.label(format!("CC : {:?}", d.solde_cc));
        ui.label(format!("Livret A : {:?}", d.solde_livret_a));
        ui.label(format!("LDD : {:?}", d.solde_ldd));
        ui.label(format!("Jauges : {} comptes", d.jauges.len()));
        ui.label(format!("Budget {} : büté {} / réel {}", d.budget_mois_label, d.total_budgete, d.total_reel));
        ui.label(format!("Courbe : {} points", d.courbe.len()));
    } else {
        ui.label("Aucune donnée disponible.");
    }
}
