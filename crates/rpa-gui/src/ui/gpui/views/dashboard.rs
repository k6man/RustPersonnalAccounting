//! Vue GPUI du Tableau de bord.
//!
//! Affiche les soldes clés, jauges de plafond, patrimoine net,
//! budget vs réel du mois et courbe du patrimoine.
//! Utilise les composants gpui-component.

use gpui_kit::{
    div, rgb, Context, IntoElement, ParentElement, Render, SharedString, Styled, Window,
};
use gpui_kit::component::chart::LineChart;
use gpui_kit::component::progress::Progress;
use gpui_kit::component::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;

use crate::viewmodel::{DashboardData, EtatJauge, Jauge};

/// Vue GPUI du tableau de bord.
pub struct DashboardView {
    data: DashboardData,
}

impl DashboardView {
    pub fn new(data: DashboardData) -> Self {
        Self { data }
    }

    /// Formate un montant Decimal en string.
    fn fmt_eur(montant: &Decimal) -> String {
        format!("{} €", montant)
    }

    /// Couleur selon l'état d'une jauge.
    fn couleur_jauge(etat: EtatJauge) -> gpui_kit::Hsla {
        match etat {
            EtatJauge::Ok => rgb(0x00ff00).into(),
            EtatJauge::Alerte => rgb(0xffaa00).into(),
            EtatJauge::Depassement => rgb(0xff0000).into(),
        }
    }

    /// Carte d'affichage d'un solde de compte.
    fn carte_solde(&self, label: &str, solde: &Option<Decimal>) -> gpui_kit::Div {
        let texte = match solde {
            Some(m) => Self::fmt_eur(m),
            None => "—".to_string(),
        };
        div()
            .flex_1()
            .p_3()
            .bg(rgb(0x2a2a3e))
            .rounded_md()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .text_sm()
                    .text_color(rgb(0xaaaaaa))
                    .child(SharedString::from(label)),
            )
            .child(
                div()
                    .text_xl()
                    .text_color(rgb(0xffffff))
                    .child(SharedString::from(texte)),
            )
    }

    /// Jauge de plafond avec Progress gpui-component.
    fn jauge_avec_progress(&self, jauge: &Jauge) -> gpui_kit::Div {
        let pourcentage = if jauge.plafond.is_zero() {
            0.0
        } else {
            (jauge.courant / jauge.plafond * Decimal::from(100))
                .to_f64()
                .unwrap_or(0.0) as f32
        };
        let couleur = Self::couleur_jauge(jauge.etat);

        div()
            .p_2()
            .bg(rgb(0x2a2a3e))
            .rounded_md()
            .flex()
            .flex_col()
            .gap_1()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(div().child(SharedString::from(jauge.compte.clone())))
                    .child(
                        div()
                            .text_color(couleur)
                            .child(SharedString::from(format!("{:.0}%", pourcentage))),
                    ),
            )
            .child(
                Progress::new(SharedString::from(format!("jauge-{}", jauge.compte)))
                    .value(pourcentage)
                    .color(couleur),
            )
    }

    /// Courbe du patrimoine net.
    fn courbe_patrimoine(&self) -> gpui_kit::Div {
        if self.data.courbe.is_empty() {
            return div()
                .p_3()
                .bg(rgb(0x2a2a3e))
                .rounded_md()
                .child(
                    div()
                        .text_color(rgb(0xaaaaaa))
                        .child(SharedString::from("Pas de données de courbe")),
                );
        }

        // Convertit les données en format LineChart
        let points: Vec<(String, f64)> = self
            .data
            .courbe
            .iter()
            .map(|(mois, montant)| {
                (
                    mois.clone(),
                    montant.to_f64().unwrap_or(0.0),
                )
            })
            .collect();

        div()
            .p_3()
            .bg(rgb(0x2a2a3e))
            .rounded_md()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_lg()
                    .text_color(rgb(0xffffff))
                    .child(SharedString::from("Courbe du patrimoine")),
            )
            .child(
                LineChart::new(points)
                    .x(|(mois, _)| mois.clone())
                    .y(|(_, val)| *val)
                    .stroke(gpui_kit::Hsla::from(rgb(0x00ff88))),
            )
    }

    /// Tableau budget vs réel.
    fn tableau_budget(&self) -> gpui_kit::Div {
        let header_row = TableRow::new()
            .child(TableHead::new().child(SharedString::from("Poste")))
            .child(TableHead::new().child(SharedString::from("Budgété")))
            .child(TableHead::new().child(SharedString::from("Réel")))
            .child(TableHead::new().child(SharedString::from("Écart")));
        
        let body_rows: Vec<_> = self
            .data
            .budget_mois
            .iter()
            .map(|item| {
                TableRow::new()
                    .child(TableCell::new().child(SharedString::from(item.compte.clone())))
                    .child(TableCell::new().child(SharedString::from(Self::fmt_eur(&item.budgete))))
                    .child(TableCell::new().child(SharedString::from(Self::fmt_eur(&item.reel))))
                    .child(TableCell::new().child(SharedString::from(Self::fmt_eur(&item.ecart()))))
            })
            .collect();
        
        div()
            .p_3()
            .bg(rgb(0x2a2a3e))
            .rounded_md()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_lg()
                    .text_color(rgb(0xffffff))
                    .child(SharedString::from(format!(
                        "Budget — {}",
                        self.data.budget_mois_label
                    ))),
            )
            .child(
                Table::new()
                    .child(TableHeader::new().child(header_row))
                    .child(TableBody::new().children(body_rows)),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(
                        div()
                            .child(SharedString::from(format!(
                                "Total budgété : {}",
                                Self::fmt_eur(&self.data.total_budgete)
                            ))),
                    )
                    .child(
                        div()
                            .child(SharedString::from(format!(
                                "Total réel : {}",
                                Self::fmt_eur(&self.data.total_reel)
                            ))),
                    )
                    .child(
                        div()
                            .text_color(if self.data.reste_a_depenser < Decimal::ZERO {
                                rgb(0xff0000)
                            } else {
                                rgb(0x00ff00)
                            })
                            .child(SharedString::from(format!(
                                "Reste : {}",
                                Self::fmt_eur(&self.data.reste_a_depenser)
                            ))),
                    ),
            )
    }
}

impl Render for DashboardView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(0x1e1e2e))
            .p_4()
            .flex()
            .flex_col()
            .gap_4()
            // Titre
            .child(
                div()
                    .text_xl()
                    .text_color(rgb(0xffffff))
                    .child(SharedString::from("Tableau de bord")),
            )
            // Soldes des comptes clés
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap_4()
                    .child(self.carte_solde("Compte Courant", &self.data.solde_cc))
                    .child(self.carte_solde("Livret A", &self.data.solde_livret_a))
                    .child(self.carte_solde("LDD", &self.data.solde_ldd)),
            )
            // Patrimoine net
            .child(
                div()
                    .p_3()
                    .bg(rgb(0x2a2a3e))
                    .rounded_md()
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .child(
                                div()
                                    .text_lg()
                                    .text_color(rgb(0xaaaaaa))
                                    .child(SharedString::from("Patrimoine net")),
                            )
                            .child(
                                div()
                                    .text_2xl()
                                    .text_color(rgb(0x00ff88))
                                    .child(SharedString::from(Self::fmt_eur(
                                        &self.data.patrimoine_net,
                                    ))),
                            ),
                    ),
            )
            // Jauges de plafond
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .text_lg()
                            .text_color(rgb(0xffffff))
                            .child(SharedString::from("Jauges de plafond")),
                    )
                    .children(self.data.jauges.iter().map(|j| self.jauge_avec_progress(j))),
            )
            // Budget vs réel
            .child(self.tableau_budget())
            // Courbe du patrimoine
            .child(self.courbe_patrimoine())
    }
}
