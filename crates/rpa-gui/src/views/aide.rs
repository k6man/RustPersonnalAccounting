//! Overlay d'aide contextuelle : liste des raccourcis clavier par onglet.
//!
//! Chaque vue d'onglet expose une fonction `raccourcis()` retournant une liste
//! structurée de raccourcis. Ce module fournit le rendu de l'overlay modale.

use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
};

/// Catégorie d'un raccourci clavier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Categorie {
    Navigation,
    Actions,
    Filtres,
    Global,
}

impl Categorie {
    /// Ordre d'affichage des catégories dans l'overlay.
    pub const ORDRE: [Categorie; 4] = [
        Categorie::Navigation,
        Categorie::Actions,
        Categorie::Filtres,
        Categorie::Global,
    ];

    /// Libellé de la catégorie pour l'affichage.
    pub fn libelle(self) -> &'static str {
        match self {
            Self::Navigation => "Navigation",
            Self::Actions => "Actions",
            Self::Filtres => "Filtres",
            Self::Global => "Global",
        }
    }
}

/// Un raccourci clavier avec sa description et sa catégorie.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Raccourci {
    /// Touche ou combinaison (ex: "Entrée", "Suppr", "Ctrl+E").
    pub touche: String,
    /// Description de l'action (ex: "Modifier la transaction").
    pub description: String,
    /// Catégorie pour le groupement dans l'overlay.
    pub categorie: Categorie,
}

impl Raccourci {
    pub fn new(
        touche: impl Into<String>,
        description: impl Into<String>,
        categorie: Categorie,
    ) -> Self {
        Self {
            touche: touche.into(),
            description: description.into(),
            categorie,
        }
    }
}

/// Raccourcis globaux présents sur tous les onglets.
pub fn raccourcis_globaux() -> Vec<Raccourci> {
    vec![
        Raccourci::new("Esc", "Retour au tableau de bord", Categorie::Global),
        Raccourci::new("q", "Quitter l'application", Categorie::Global),
        Raccourci::new("?", "Afficher/fermer cette aide", Categorie::Global),
        Raccourci::new("F1..F9", "Changer d'onglet", Categorie::Global),
    ]
}

/// Dessine l'overlay d'aide contextuelle.
pub fn afficher_aide(f: &mut Frame, area: Rect, raccourcis: &[Raccourci], titre_onglet: &str) {
    // Grouper par catégorie.
    let mut groupes: std::collections::BTreeMap<Categorie, Vec<&Raccourci>> =
        std::collections::BTreeMap::new();
    for r in raccourcis {
        groupes.entry(r.categorie).or_default().push(r);
    }

    // Calculer la hauteur nécessaire : ligne de titre de contenu + ligne
    // vide, puis pour chaque catégorie présente son titre, une ligne par
    // raccourci et une ligne vide, puis le pied « ?: fermer », plus les
    // 2 bordures du bloc.
    let nb_lignes = groupes.len() * 2 + // titre de catégorie + ligne vide
        raccourcis.len() + // une ligne par raccourci
        5; // titre de contenu + ligne vide + pied + 2 bordures
    let hauteur = (nb_lignes as u16).min(area.height.saturating_sub(4));
    let largeur = 60.min(area.width.saturating_sub(4));

    let zone = Rect {
        x: area.x + (area.width.saturating_sub(largeur)) / 2,
        y: area.y + (area.height.saturating_sub(hauteur)) / 2,
        width: largeur,
        height: hauteur,
    };

    f.render_widget(Clear, zone);

    // Construire le contenu.
    let mut lignes: Vec<Line> = Vec::new();
    lignes.push(
        Line::from(format!(" Raccourcis — {} ", titre_onglet)).style(
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        ),
    );
    lignes.push(Line::from(""));

    for cat in Categorie::ORDRE {
        if let Some(items) = groupes.get(&cat)
            && !items.is_empty()
        {
            lignes.push(
                Line::from(format!(" {} ", cat.libelle())).style(
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::BOLD),
                ),
            );
            for r in items {
                let touche_fmt = format!("  {:<12}", r.touche);
                lignes.push(Line::from(vec![
                    Span::styled(touche_fmt, Style::default().fg(Color::Cyan)),
                    Span::from(r.description.clone()),
                ]));
            }
            lignes.push(Line::from(""));
        }
    }

    lignes.push(Line::from("  ?: fermer cette aide").style(Style::default().fg(Color::DarkGray)));

    let bloc = Block::default()
        .borders(Borders::ALL)
        .title(format!(" Aide — {} ", titre_onglet))
        .style(Style::default().fg(Color::White).bg(Color::DarkGray));

    let paragraph = Paragraph::new(lignes).block(bloc);
    f.render_widget(paragraph, zone);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_raccourci_new() {
        let r = Raccourci::new("Entrée", "Modifier", Categorie::Actions);
        assert_eq!(r.touche, "Entrée");
        assert_eq!(r.description, "Modifier");
        assert_eq!(r.categorie, Categorie::Actions);
    }

    #[test]
    fn test_categorie_libelle() {
        assert_eq!(Categorie::Navigation.libelle(), "Navigation");
        assert_eq!(Categorie::Actions.libelle(), "Actions");
        assert_eq!(Categorie::Filtres.libelle(), "Filtres");
        assert_eq!(Categorie::Global.libelle(), "Global");
    }

    #[test]
    fn test_raccourcis_globaux() {
        let globaux = raccourcis_globaux();
        assert!(!globaux.is_empty());
        assert!(globaux.iter().all(|r| r.categorie == Categorie::Global));
        // Vérifier que les raccourcis essentiels sont présents.
        assert!(globaux.iter().any(|r| r.touche == "Esc"));
        assert!(globaux.iter().any(|r| r.touche == "q"));
        assert!(globaux.iter().any(|r| r.touche == "?"));
    }

    #[test]
    fn rendu_affiche_toutes_les_lignes_y_compris_le_pied() {
        // Non-régression : la hauteur allouée manquait une ligne, ce qui
        // clipait le pied « ?: fermer cette aide » à chaque ouverture.
        let raccourcis = raccourcis_globaux();
        let backend = ratatui::backend::TestBackend::new(120, 40);
        let mut terminal = ratatui::Terminal::new(backend).unwrap();
        terminal
            .draw(|f| {
                let area = f.size();
                afficher_aide(f, area, &raccourcis, "Journal");
            })
            .unwrap();
        let texte: String = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(
            texte.contains("?: fermer cette aide"),
            "le pied de l'overlay est visible : {texte:?}"
        );
    }
}
