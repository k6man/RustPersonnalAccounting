//! Vue GPUI du Journal.
//!
//! Affiche les transactions du ledger dans une table interactive.

use gpui_kit::{
    div, rgb, Context, IntoElement, ParentElement, Render, SharedString, Styled, Window,
};
use gpui_kit::component::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};

use crate::viewmodel::{JournalData, LigneJournal};

/// Vue GPUI du journal.
pub struct JournalView {
    data: JournalData,
}

impl JournalView {
    pub fn new(data: JournalData) -> Self {
        Self { data }
    }

    /// Formate une date.
    fn fmt_date(date: &rustledger_core::NaiveDate) -> String {
        date.to_string()
    }

    /// Construit une ligne de table pour une transaction.
    fn ligne_table(&self, ligne: &LigneJournal) -> TableRow {
        let montant = ligne
            .montant
            .map(|m| format!("{} €", m))
            .unwrap_or_else(|| "—".to_string());
        let tiers = ligne.tiers.clone().unwrap_or_else(|| "—".to_string());

        TableRow::new()
            .child(TableCell::new().child(SharedString::from(Self::fmt_date(&ligne.date))))
            .child(TableCell::new().child(SharedString::from(tiers)))
            .child(TableCell::new().child(SharedString::from(ligne.libelle.clone())))
            .child(TableCell::new().child(SharedString::from(montant)))
    }
}

impl Render for JournalView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        // En-tête de la table
        let header_row = TableRow::new()
            .child(TableHead::new().child(SharedString::from("Date")))
            .child(TableHead::new().child(SharedString::from("Tiers")))
            .child(TableHead::new().child(SharedString::from("Libellé")))
            .child(TableHead::new().child(SharedString::from("Montant")));

        // Lignes de données
        let body_rows: Vec<_> = self
            .data
            .lignes
            .iter()
            .map(|l| self.ligne_table(l))
            .collect();

        div()
            .size_full()
            .bg(rgb(0x1e1e2e))
            .p_4()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .text_xl()
                    .text_color(rgb(0xffffff))
                    .child(SharedString::from("Journal")),
            )
            .child(
                div()
                    .p_3()
                    .bg(rgb(0x2a2a3e))
                    .rounded_md()
                    .child(
                        Table::new()
                            .child(TableHeader::new().child(header_row))
                            .child(TableBody::new().children(body_rows)),
                    ),
            )
    }
}
