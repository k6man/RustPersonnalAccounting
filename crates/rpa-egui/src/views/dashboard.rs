//! Vue egui : Tableau de bord.

use egui::{Color32, RichText, Ui};

use rpa_app::viewmodel::{DashboardData, EtatJauge};
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;

/// Formate un montant en EUR.
fn eur(m: Decimal) -> String {
    format!("{} €", m.round_dp(2))
}

/// Couleur selon l'état d'une jauge.
fn couleur_etat(etat: EtatJauge) -> Color32 {
    match etat {
        EtatJauge::Ok => Color32::GREEN,
        EtatJauge::Alerte => Color32::YELLOW,
        EtatJauge::Depassement => Color32::RED,
    }
}

/// Rend le tableau de bord egui.
pub fn render(ui: &mut Ui, data: Option<&DashboardData>) {
    ui.heading("Tableau de bord");
    ui.separator();

    if let Some(d) = data {
        // 1. Soldes des comptes clés
        ui.group(|ui| {
            ui.label(RichText::new("Soldes").strong());
            ui.label(format!(
                "  Compte courant : {}",
                d.solde_cc.map_or("–".to_string(), eur)
            ));
            ui.label(format!(
                "  Livret A       : {}",
                d.solde_livret_a.map_or("–".to_string(), eur)
            ));
            ui.label(format!(
                "  LDD            : {}",
                d.solde_ldd.map_or("–".to_string(), eur)
            ));
        });

        ui.add_space(8.0);

        // 2. Jauges de plafond
        if !d.jauges.is_empty() {
            ui.group(|ui| {
                ui.label(RichText::new("Plafonds d'épargne").strong());
                for jauge in &d.jauges {
                    let fraction = (jauge.courant / jauge.plafond).min(Decimal::ONE);
                    let pourcentage = (fraction * Decimal::from(100)).round_dp(0);
                    let couleur = couleur_etat(jauge.etat);
                    ui.horizontal(|ui| {
                        ui.label(format!("{} :", jauge.compte));
                        ui.add(
                            egui::ProgressBar::new(fraction.to_f32().unwrap_or(0.0))
                                .show_percentage()
                                .desired_width(200.0),
                        );
                        ui.colored_label(couleur, format!("{} %", pourcentage));
                    });
                }
            });
            ui.add_space(8.0);
        }

        // 3. Patrimoine net
        ui.group(|ui| {
            ui.label(
                RichText::new(format!("Patrimoine net : {}", eur(d.patrimoine_net)))
                    .strong()
                    .color(Color32::CYAN),
            );
        });

        ui.add_space(8.0);

        // 4. Budget vs réel du mois
        ui.group(|ui| {
            ui.label(RichText::new(format!("Budget {} ", d.budget_mois_label)).strong());
            ui.label(format!("  Bütété : {}", eur(d.total_budgete)));
            ui.label(format!("  Réel   : {}", eur(d.total_reel)));
            ui.label(format!("  Reste  : {}", eur(d.reste_a_depenser)));
            if !d.budget_mois.is_empty() {
                ui.label(format!("  {} postes", d.budget_mois.len()));
            }
        });

        ui.add_space(8.0);

        // 5. Courbe du patrimoine (résumé)
        if !d.courbe.is_empty() {
            ui.group(|ui| {
                ui.label(RichText::new("Courbe du patrimoine").strong());
                let premier = d.courbe.first().unwrap();
                let dernier = d.courbe.last().unwrap();
                ui.label(format!(
                    "  {} → {} : {} → {}",
                    premier.0,
                    dernier.0,
                    eur(premier.1),
                    eur(dernier.1)
                ));
                ui.label(format!("  {} points", d.courbe.len()));
            });
        }
    } else {
        ui.label("Aucune donnée disponible. Le ledger est en cours de chargement...");
    }
}
