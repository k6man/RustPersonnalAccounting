//! Vue principale GPUI avec barre d'onglets.
//!
//! Utilise TabBar de gpui-component pour la navigation par onglets.

use gpui_kit::{
    div, rgb, AppContext, Context, IntoElement, ParentElement, Render, SharedString, Styled, Window,
};
use gpui_kit::component::tab::{Tab, TabBar};

use crate::ui::gpui::views::dashboard::DashboardView;
use crate::ui::gpui::views::journal::JournalView;
use crate::ui::gpui::views::saisie::SaisieView;
use crate::viewmodel::{DashboardData, JournalData};

/// Écrans disponibles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ecran {
    TableauDeBord,
    Journal,
    Saisie,
    Budget,
    Rapports,
    Graphiques,
    Git,
    Import,
    Epargne,
}

impl Ecran {
    fn tous() -> &'static [Ecran] {
        &[
            Ecran::TableauDeBord,
            Ecran::Journal,
            Ecran::Saisie,
            Ecran::Budget,
            Ecran::Rapports,
            Ecran::Graphiques,
            Ecran::Git,
            Ecran::Import,
            Ecran::Epargne,
        ]
    }

    fn libelle(&self) -> &'static str {
        match self {
            Ecran::TableauDeBord => "Tableau de bord",
            Ecran::Journal => "Journal",
            Ecran::Saisie => "Saisie",
            Ecran::Budget => "Budget",
            Ecran::Rapports => "Rapports",
            Ecran::Graphiques => "Graphiques",
            Ecran::Git => "Git",
            Ecran::Import => "Import",
            Ecran::Epargne => "Épargne",
        }
    }

    fn index(&self) -> usize {
        Self::tous().iter().position(|e| e == self).unwrap_or(0)
    }

    fn depuis_index(index: usize) -> Self {
        Self::tous().get(index).copied().unwrap_or(Ecran::TableauDeBord)
    }
}

/// Vue principale avec navigation par onglets.
pub struct MainView {
    dashboard_data: DashboardData,
    journal_data: JournalData,
    ecran_actif: Ecran,
}

impl MainView {
    pub fn new(dashboard_data: DashboardData, journal_data: JournalData) -> Self {
        Self {
            dashboard_data,
            journal_data,
            ecran_actif: Ecran::TableauDeBord,
        }
    }

    /// Change l'écran actif.
    fn changer_ecran(&mut self, ecran: Ecran, cx: &mut Context<Self>) {
        self.ecran_actif = ecran;
        cx.notify();
    }

    /// Barre d'onglets de navigation.
    fn barre_onglets(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.ecran_actif.index();
        let weak_self = cx.weak_entity();
        
        TabBar::new(SharedString::from("navigation"))
            .selected_index(selected)
            .children(
                Ecran::tous()
                    .iter()
                    .map(|e| Tab::from(SharedString::from(e.libelle()))),
            )
            .on_click(move |index, _window, cx| {
                if let Some(this) = weak_self.upgrade() {
                    let ecran = Ecran::depuis_index(*index);
                    this.update(cx, |this, cx| {
                        this.changer_ecran(ecran, cx);
                    });
                }
            })
    }

    /// Contenu de l'écran actif.
    fn contenu(&self, _window: &mut Window, cx: &mut Context<Self>) -> gpui_kit::AnyElement {
        match self.ecran_actif {
            Ecran::TableauDeBord => {
                let data = self.dashboard_data.clone();
                let dashboard = cx.new(|_| DashboardView::new(data));
                dashboard.into_any_element()
            }
            Ecran::Journal => {
                let data = self.journal_data.clone();
                let journal = cx.new(|_| JournalView::new(data));
                journal.into_any_element()
            }
            Ecran::Saisie => {
                let saisie = cx.new(|cx| SaisieView::new(_window, cx));
                saisie.into_any_element()
            }
            _ => div()
                .size_full()
                .bg(rgb(0x1e1e2e))
                .flex()
                .justify_center()
                .items_center()
                .child(
                    div()
                        .text_xl()
                        .text_color(rgb(0xaaaaaa))
                        .child(SharedString::from(format!(
                            "Écran {} — à venir",
                            self.ecran_actif.libelle()
                        ))),
                )
                .into_any_element(),
        }
    }
}

impl Render for MainView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .bg(rgb(0x1e1e2e))
            .flex()
            .flex_col()
            .child(self.barre_onglets(cx))
            .child(
                div()
                    .flex_1()
                    .child(self.contenu(window, cx)),
            )
    }
}
