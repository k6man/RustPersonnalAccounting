//! Vue egui : Journal.

use egui::{Ui, RichText, Color32};

use rpa_app::viewmodel::JournalData;
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;

/// Formate un montant en EUR.
fn eur(m: Decimal) -> String {
    format!("{} €", m.round_dp(2))
}

/// Rend le journal egui.
pub fn render(ui: &mut Ui, data: Option<&JournalData>) {
    ui.heading("Journal");
    ui.separator();

    // Champ de filtre
    ui.horizontal(|ui| {
        ui.label("Filtre :");
        ui.text_edit_singleline(&mut String::new());
    });
    ui.add_space(8.0);

    if let Some(d) = data {
        ui.label(format!("{} transactions", d.lignes.len()));
        ui.separator();

        // En-têtes du tableau
        ui.horizontal(|ui| {
            ui.label(RichText::new("Date").strong());
            ui.label(RichText::new("Libellé").strong());
            ui.label(RichText::new("Montant").strong());
            ui.label(RichText::new("Catégories").strong());
        });
        ui.separator();

        // Liste des transactions (limité à 50 pour la démo)
        egui::ScrollArea::vertical().show(ui, |ui| {
            for ligne in d.lignes.iter().take(50) {
                ui.horizontal(|ui| {
                    ui.label(format!("{}", ligne.date));
                    ui.label(&ligne.libelle);
                    if let Some(m) = ligne.montant {
                        ui.label(eur(m));
                    } else {
                        ui.label("–");
                    }
                    ui.label(&ligne.categories);
                });
                ui.separator();
            }
            if d.lignes.len() > 50 {
                ui.label(format!("... et {} autres", d.lignes.len() - 50));
            }
        });
    } else {
        ui.label("Aucune donnée disponible. Le ledger est en cours de chargement...");
    }
}
