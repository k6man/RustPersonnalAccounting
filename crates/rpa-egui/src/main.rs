//! Point d'entrée de l'application GUI egui « Comptabilité du foyer ».
//!
//! Usage : `rpa-egui [chemin/vers/main.beancount]` — sinon, chaîne de
//! résolution standard (variable `RPA_LEDGER`, puis config, puis exemple).
//! `COMPTA_ECRAN=<ecran>` ouvre directement l'écran demandé au démarrage.

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_title("Comptabilité du foyer"),
        ..Default::default()
    };

    eframe::run_native(
        "Comptabilité du foyer",
        options,
        Box::new(|cc| {
            // Charge des fonts avec support Unicode (français, accents)
            let mut fonts = egui::FontDefinitions::default();
            fonts.font_data.insert(
                "inter".to_owned(),
                std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
                    "../assets/fonts/Inter-Regular.ttf"
                ))),
            );
            fonts.families.insert(
                egui::FontFamily::Proportional,
                vec!["inter".to_owned()],
            );
            fonts.families.insert(
                egui::FontFamily::Monospace,
                vec!["inter".to_owned()],
            );
            cc.egui_ctx.set_fonts(fonts);

            Ok(Box::new(rpa_egui::app::App::default()))
        }),
    )
}
