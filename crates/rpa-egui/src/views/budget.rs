//! Vue egui : Budget.

use egui::{Ui, RichText, Color32, ScrollArea};

use rpa_app::viewmodel::UiData;
use rpa_budget::grid::BudgetGrid;
use rust_decimal::Decimal;

/// Formate un montant en EUR.
fn eur(m: Decimal) -> String {
    format!("{} €", m.round_dp(2))
}

const MOIS: [&str; 12] = [
    "Jan", "Fév", "Mar", "Avr", "Mai", "Juin",
    "Juil", "Aoû", "Sep", "Oct", "Nov", "Déc",
];

/// Rend la grille budgétaire egui.
pub fn render(ui: &mut Ui, ui_data: Option<&UiData>) {
    ui.heading("Budget");
    ui.separator();

    if let Some(data) = ui_data {
        if data.grilles.is_empty() {
            ui.label("Aucun budget défini pour cette année.");
            return;
        }

        // Affiche la première année
        if let Some((&annee, grille)) = data.grilles.iter().next() {
            render_grille(ui, annee, grille);
        }
    } else {
        ui.label("Données budgétaires en cours de chargement...");
    }
}

fn render_grille(ui: &mut Ui, annee: i16, grille: &BudgetGrid) {
    ui.group(|ui| {
        ui.label(RichText::new(format!("Budget {} ", annee)).strong());
        ui.label(format!("{} postes budgétés", grille.rows.len()));
        if !grille.warnings.is_empty() {
            ui.colored_label(Color32::YELLOW, format!("{} avertissements", grille.warnings.len()));
        }
    });

    ui.add_space(8.0);

    ScrollArea::vertical().show(ui, |ui| {
        for row in &grille.rows {
            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&row.account).strong());
                    ui.label(format!("({})", row.currency));
                    ui.label(format!("Total annuel : {}", eur(row.budgeted_year())));
                });
                ui.separator();

                // Grille mensuelle simplifiée : budget vs réel
                ui.horizontal_wrapped(|ui| {
                    for (i, cell) in row.cells.iter().enumerate() {
                        let mois = MOIS[i];
                        let ecart = cell.remaining();
                        let couleur = if ecart.is_negative() { Color32::RED } else { Color32::GREEN };
                        ui.vertical(|ui| {
                            ui.label(RichText::new(mois).small());
                            ui.label(format!("B: {}", eur(cell.budgeted)));
                            ui.colored_label(couleur, format!("R: {}", eur(cell.actual)));
                        });
                    }
                });
            });
            ui.add_space(4.0);
        }
    });
}
