//! Vue GPUI de la Saisie.
//!
//! Formulaire interactif pour saisir une nouvelle transaction.

use gpui_kit::component::{
    button::{Button, ButtonVariants},
    input::{Input, InputState},
};
use gpui_kit::*;

/// Vue GPUI de la saisie.
pub struct SaisieView {
    // États des champs de formulaire
    date: Entity<InputState>,
    tiers: Entity<InputState>,
    libelle: Entity<InputState>,
    // Focus handle pour le premier champ
    focus_handle: FocusHandle,
}

impl SaisieView {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle().tab_stop(true);
        let view = Self {
            date: cx.new(|cx| InputState::new(window, cx).placeholder("AAAA-MM-JJ")),
            tiers: cx.new(|cx| InputState::new(window, cx).placeholder("Tiers")),
            libelle: cx.new(|cx| InputState::new(window, cx).placeholder("Libellé")),
            focus_handle,
        };
        // Focus le premier champ au démarrage
        view.focus_handle.focus(window, cx);
        view
    }

    /// Valide la saisie.
    fn valider(&mut self, cx: &mut Context<Self>) {
        let date = self.date.read(cx).value().to_string();
        let tiers = self.tiers.read(cx).value().to_string();
        let libelle = self.libelle.read(cx).value().to_string();
        eprintln!("Saisie validée : date={}, tiers={}, libelle={}", date, tiers, libelle);
    }
}

impl Focusable for SaisieView {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for SaisieView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p_4()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .text_xl()
                    .text_color(rgb(0xffffff))
                    .child(SharedString::from("Saisie")),
            )
            // Inputs avec track_focus
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .track_focus(&self.focus_handle)
                            .child(SharedString::from("Date"))
                            .child(Input::new(&self.date)),
                    )
                    .child(
                        div()
                            .child(SharedString::from("Tiers"))
                            .child(Input::new(&self.tiers)),
                    )
                    .child(
                        div()
                            .child(SharedString::from("Libellé"))
                            .child(Input::new(&self.libelle)),
                    ),
            )
            .child(
                Button::new("valider")
                    .label("Valider")
                    .primary()
                    .on_click(cx.listener(|this, _event, _window, cx| {
                        this.valider(cx);
                    })),
            )
    }
}
