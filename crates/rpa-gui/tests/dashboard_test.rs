//! Tests unitaires pour le DashboardView GPUI.

#[cfg(test)]
mod tests {
    use rust_decimal::Decimal;

    use rpa_gui::ui::gpui::views::dashboard::DashboardView;
    use rpa_gui::viewmodel::{DashboardData, EtatJauge, Jauge};

    /// Crée des données factices pour les tests.
    fn mock_dashboard_data() -> DashboardData {
        DashboardData {
            solde_cc: Some(Decimal::new(123456, 2)),
            solde_livret_a: Some(Decimal::new(500000, 2)),
            solde_ldd: Some(Decimal::new(300000, 2)),
            jauges: vec![
                Jauge {
                    compte: "Livret A".to_string(),
                    plafond: Decimal::new(22950, 2),
                    courant: Decimal::new(500000, 2),
                    etat: EtatJauge::Depassement,
                },
                Jauge {
                    compte: "LDD".to_string(),
                    plafond: Decimal::new(12000, 2),
                    courant: Decimal::new(300000, 2),
                    etat: EtatJauge::Depassement,
                },
            ],
            patrimoine_net: Decimal::new(1234567, 2),
            budget_mois: vec![],
            budget_mois_label: "2026-03".to_string(),
            total_budgete: Decimal::new(80000, 2),
            total_reel: Decimal::new(65000, 2),
            reste_a_depenser: Decimal::new(15000, 2),
            budget_avertissements: vec![],
            courbe: vec![],
        }
    }

    #[test]
    fn dashboard_view_cree_sans_panic() {
        let data = mock_dashboard_data();
        let _view = DashboardView::new(data);
        // Si on arrive ici, la création a réussi
    }

    #[test]
    fn dashboard_view_avec_donnees_vides() {
        let data = DashboardData {
            solde_cc: None,
            solde_livret_a: None,
            solde_ldd: None,
            jauges: vec![],
            patrimoine_net: Decimal::ZERO,
            budget_mois: vec![],
            budget_mois_label: String::new(),
            total_budgete: Decimal::ZERO,
            total_reel: Decimal::ZERO,
            reste_a_depenser: Decimal::ZERO,
            budget_avertissements: vec![],
            courbe: vec![],
        };
        let _view = DashboardView::new(data);
    }

    #[test]
    fn dashboard_view_avec_jauges_vides() {
        let mut data = mock_dashboard_data();
        data.jauges = vec![];
        let _view = DashboardView::new(data);
    }

    #[test]
    fn dashboard_view_avec_soldes_none() {
        let mut data = mock_dashboard_data();
        data.solde_cc = None;
        data.solde_livret_a = None;
        data.solde_ldd = None;
        let _view = DashboardView::new(data);
    }
}
