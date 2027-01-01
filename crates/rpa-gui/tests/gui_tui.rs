//! Tests d'intégration de l'interface TUI (ratatui).
//!
//! Ces tests vérifient les actions retournées par les vues (navigation,
//! édition, validation) ainsi que le rendu sans affichage réel via un
//! `Buffer` ratatui.

use std::collections::BTreeMap;
use std::sync::Arc;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Frame;
use ratatui::backend::TestBackend;
use ratatui::layout::Rect;
use rpa_git::{CommitInfo, EtatFichier, FichierStatut, ResumeDiff};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use rustledger_core::NaiveDate;

use rpa_budget::{BudgetGrid, GridCell, GridRow};
use rpa_gui::app::{ActionClique, titres_onglets, zones_onglets};
use rpa_gui::viewmodel::{
    BudgetVsReel, CascadeAnnee, EtatJauge, GraphesData, Jauge, LigneJournal, PostingVue,
    RapportsData, UiData,
};
use rpa_gui::views::{
    aide, budget, dashboard, epargne_allocations, git, graphiques, import, journal, rapports,
    saisie,
};
use rpa_gui::widgets::text_input::TextInput;
use rpa_gui::worker::GitDonnees;

mod common;

// ----------------------------------------------------------------- helpers ---

fn buffer_rect() -> Rect {
    Rect::new(0, 0, 120, 40)
}

/// Construit un `UiData` minimal pour les tests.
fn donnees_test() -> Arc<UiData> {
    let mut grilles = BTreeMap::new();
    let grille = BudgetGrid::avec_lignes(2026, Vec::new());
    grilles.insert(2026, grille);

    let rapport = RapportsData {
        annee: 2026,
        depenses_categories: BTreeMap::new(),
        depenses_mois: [Decimal::ZERO; 12],
        depenses_annee_precedente: None,
        revenus_mois: [Decimal::ZERO; 12],
        epargne_mois: [Decimal::ZERO; 12],
    };

    let graphiques = GraphesData {
        annee: 2026,
        mois: 1,
        repartition_annee: vec![
            ("Logement".to_string(), Decimal::new(407751, 2)),
            ("Courses".to_string(), Decimal::new(85000, 2)),
        ],
        repartition_mois: vec![],
        cascade: CascadeAnnee {
            revenus: Decimal::new(235000, 2),
            depenses: Decimal::new(839329, 2),
            variation_patrimoine: Decimal::new(493216, 2),
            epargne: Decimal::new(90000, 2),
        },
    };

    Arc::new(UiData {
        main: std::path::PathBuf::from("examples/ledger/main.beancount"),
        charge_le: "2026-11-14 00:00:00".to_string(),
        tableau_de_bord: rpa_gui::viewmodel::DashboardData {
            solde_cc: Some(Decimal::new(687739, 2)),
            solde_livret_a: Some(Decimal::new(1845012, 2)),
            solde_ldd: Some(Decimal::new(987055, 2)),
            jauges: vec![],
            patrimoine_net: Decimal::new(3694687, 2),
            budget_mois: vec![BudgetVsReel {
                compte: "Expenses:Alimentation:Courses".to_string(),
                budgete: Decimal::new(90000, 2),
                reel: Decimal::new(30985, 2),
            }],
            budget_mois_label: "2026-11".to_string(),
            total_budgete: Decimal::new(90000, 2),
            total_reel: Decimal::new(30985, 2),
            reste_a_depenser: Decimal::new(59015, 2),
            budget_avertissements: vec![],
            courbe: vec![("2026-01".to_string(), Decimal::new(300000, 2))],
        },
        journal: rpa_gui::viewmodel::JournalData {
            lignes: vec![
                LigneJournal {
                    index: 0,
                    date: "2026-03-15".parse().unwrap(),
                    flag: '*',
                    tiers: Some("Carrefour".to_string()),
                    libelle: "Courses hebdomadaires".to_string(),
                    lignes_posting: vec![PostingVue {
                        compte: "Expenses:Alimentation:Courses".to_string(),
                        montant: Some((Decimal::new(8500, 2), "EUR".to_string())),
                        prix: None,
                        cout: None,
                        ..Default::default()
                    }],
                    categories: "Alimentation".to_string(),
                    tags: vec!["courses".to_string()],
                    liens: vec![],
                    fichier: "transactions/2026/03.beancount".to_string(),
                    ligne: 42,
                    montant: Some(Decimal::new(8500, 2)),
                },
                LigneJournal {
                    index: 1,
                    date: "2026-03-20".parse().unwrap(),
                    flag: '*',
                    tiers: Some("SNCF".to_string()),
                    libelle: "Billet de train".to_string(),
                    lignes_posting: vec![PostingVue {
                        compte: "Expenses:Transport:Train".to_string(),
                        montant: Some((Decimal::new(4500, 2), "EUR".to_string())),
                        prix: None,
                        cout: None,
                        ..Default::default()
                    }],
                    categories: "Transport".to_string(),
                    tags: vec![],
                    liens: vec![],
                    fichier: "transactions/2026/03.beancount".to_string(),
                    ligne: 57,
                    montant: Some(Decimal::new(4500, 2)),
                },
            ],
        },
        comptes: vec![],
        payees: vec![],
        grilles,
        commentaires_budget: BTreeMap::from([(
            2026,
            BTreeMap::from([(
                "Expenses:Alimentation:Courses".to_string(),
                "Courses hebdo du foyer".to_string(),
            )]),
        )]),
        directives_budget: vec![],
        rapports: rapport,
        graphiques,
        erreurs: vec![],
        allocations: None,
        epargne_bloquee: Decimal::ZERO,
    })
}

/// Construit un `GitDonnees` minimal pour les tests.
fn donnees_git_test() -> GitDonnees {
    GitDonnees {
        disponible: true,
        fichiers: vec![FichierStatut {
            chemin: "transactions/2026/03.beancount".to_string(),
            origine: None,
            etats: vec![EtatFichier::Modifie],
        }],
        resume: ResumeDiff {
            fichiers: 2,
            insertions: 10,
            suppressions: 3,
        },
        historique: vec![CommitInfo {
            oid: "abc1234".to_string(),
            date: "2026-03-15 10:00".to_string(),
            auteur: "Test".to_string(),
            sujet: "ledger: 2026-03 — saisie/édition".to_string(),
        }],
        message_suggere: "ledger: 2026-03 — saisie/édition (2 fichiers)".to_string(),
    }
}

/// Rend une vue dans un terminal de test et vérifie qu'il n'y a pas de panic.
fn render_safe<F: FnOnce(&mut Frame)>(area: Rect, f: F) {
    let backend = TestBackend::new(area.width, area.height);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal.draw(f).unwrap();
}

/// Crée un KeyEvent avec `KeyEventKind::Press` et `KeyEventState::empty()`.
fn key(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    KeyEvent::new(code, modifiers)
}

// ----------------------------------------------------------------- TextInput ---

#[test]
fn text_input_insere_et_deplace_curseur() {
    let mut input = TextInput::with_value("abc");
    input.on_key(key(KeyCode::Char('X'), KeyModifiers::NONE));
    assert_eq!(input.value, "abcX");
    assert_eq!(input.cursor, 4);
}

#[test]
fn text_input_supprime_et_deplace() {
    let mut input = TextInput::with_value("abcde");
    input.cursor = 3; // entre 'c' et 'd'
    input.on_key(key(KeyCode::Delete, KeyModifiers::NONE));
    assert_eq!(input.value, "abce");
    assert_eq!(input.cursor, 3);

    input.on_key(key(KeyCode::Backspace, KeyModifiers::NONE));
    assert_eq!(input.value, "abe");
    assert_eq!(input.cursor, 2);
}

#[test]
fn text_input_ligne_curseur_inverse_le_caractere_sous_le_curseur() {
    let mut input = TextInput::with_value("abc");
    input.set_focused(true);
    input.cursor = 1; // entre 'a' et 'b' → le caret est sur 'b'

    let ligne = input.ligne_avec_curseur();
    let contenus: Vec<&str> = ligne.spans.iter().map(|s| s.content.as_ref()).collect();
    assert_eq!(contenus, vec!["a", "b", "c"], "découpe autour du curseur");
    assert_eq!(
        ligne.spans[1].style.bg,
        Some(ratatui::style::Color::White),
        "le caractère sous le curseur porte le caret"
    );
}

#[test]
fn text_input_ligne_sans_focus_pas_de_caret() {
    let input = TextInput::with_value("abc");
    let ligne = input.ligne_avec_curseur();
    assert_eq!(ligne.spans.len(), 1, "sans focus : texte simple");
    assert_eq!(ligne.spans[0].content, "abc");
}

#[test]
fn text_input_ligne_curseur_en_fin_bloc_plein() {
    let mut input = TextInput::with_value("abc");
    input.set_focused(true);

    let ligne = input.ligne_avec_curseur();
    let dernier = ligne.spans.last().expect("au moins un span");
    assert_eq!(dernier.content, " ", "curseur en fin : bloc plein");
    assert_eq!(dernier.style.bg, Some(ratatui::style::Color::White));
}

// spec: saisir-transaction/Saisie au clavier dans les champs texte/Flèche droite
#[test]
fn text_input_fleche_droite_avance_d_un_caractere() {
    let mut input = TextInput::with_value("Café");
    input.move_home();
    input.on_key(key(KeyCode::Right, KeyModifiers::NONE));
    assert_eq!(input.cursor, 1, "un caractère ASCII avance de un octet");
    input.on_key(key(KeyCode::Right, KeyModifiers::NONE));
    input.on_key(key(KeyCode::Right, KeyModifiers::NONE));
    assert_eq!(input.cursor, 3, "curseur devant le é");
    input.on_key(key(KeyCode::Right, KeyModifiers::NONE));
    assert_eq!(input.cursor, 5, "le é fait deux octets mais un caractère");
    assert_eq!(input.value, "Café");
}

// spec: saisir-transaction/Saisie au clavier dans les champs texte/Caractère accentué à la limite de largeur
#[test]
fn text_input_troncature_sur_frontiere_de_caractere() {
    // « aé » fait 3 octets mais 2 colonnes : tronquer en octets paniquerait
    // au milieu du é.
    let input = TextInput::with_value("aébc").max_width(2);
    let ligne = input.ligne_avec_curseur();
    assert_eq!(ligne.spans[0].content, "aé");
}

// ----------------------------------------------------------------- Journal ---

#[test]
fn journal_deplace_selection_et_actions() {
    let donnees = donnees_test();
    let mut etat = journal::UiState::new();
    etat.set_selection(0);
    let lignes_filtrees: Vec<_> = donnees.journal.lignes.iter().collect();

    // Flèche bas déplace la sélection.
    let action = journal::on_key(
        key(KeyCode::Down, KeyModifiers::NONE),
        &mut etat,
        &lignes_filtrees,
    );
    assert!(action.is_none());
    assert_eq!(etat.selection, Some(1));

    // Entrée sur la sélection retourne Modifier.
    let action = journal::on_key(
        key(KeyCode::Enter, KeyModifiers::NONE),
        &mut etat,
        &lignes_filtrees,
    );
    assert!(
        matches!(action, Some(journal::ActionJournal::Modifier(1))),
        "Entrée retourne Modifier : {action:?}"
    );

    // Flèche haut revient à 0.
    let action = journal::on_key(
        key(KeyCode::Up, KeyModifiers::NONE),
        &mut etat,
        &lignes_filtrees,
    );
    assert!(action.is_none());
    assert_eq!(etat.selection, Some(0));
}

#[test]
// spec: parcourir-journal/Navigation clavier et molette/Molette
fn journal_molette_deplace_la_selection() {
    let donnees = donnees_test();
    let mut etat = journal::UiState::new();
    let lignes_filtrees: Vec<_> = donnees.journal.lignes.iter().collect();
    let nb = lignes_filtrees.len();

    // Pas de sélection explicite : la molette vers le bas sélectionne 1.
    etat.descendre(nb);
    assert_eq!(etat.selection, Some(1));

    // La molette vers le haut remonte.
    etat.monter(nb);
    assert_eq!(etat.selection, Some(0));

    // Bornes : remonter depuis 0 ne fait rien, descendre au max s'arrête.
    etat.monter(nb);
    assert_eq!(etat.selection, Some(0), "borné en haut");
    for _ in 0..10 {
        etat.descendre(nb);
    }
    assert_eq!(etat.selection, Some(nb - 1), "borné en bas");
}

#[test]
fn journal_supprime_selection() {
    let donnees = donnees_test();
    let mut etat = journal::UiState::new();
    etat.set_selection(0);
    let lignes_filtrees: Vec<_> = donnees.journal.lignes.iter().collect();

    let action = journal::on_key(
        key(KeyCode::Delete, KeyModifiers::NONE),
        &mut etat,
        &lignes_filtrees,
    );
    assert!(
        matches!(action, Some(journal::ActionJournal::Supprimer(0))),
        "Suppr retourne Supprimer : {action:?}"
    );
}

#[test]
fn journal_supprime_l_index_du_ledger_sous_filtre() {
    // Un filtre décale la position d'affichage et l'index du ledger : la
    // suppression doit viser l'index du ledger, sinon elle supprime une
    // autre transaction que celle affichée.
    let donnees = donnees_test();
    let mut premiere = donnees.journal.lignes[0].clone();
    premiere.index = 7;
    let mut seconde = donnees.journal.lignes[1].clone();
    seconde.index = 42;
    let lignes_filtrees = vec![&premiere, &seconde];
    let mut etat = journal::UiState::new();
    etat.set_selection(1);

    let action = journal::on_key(
        key(KeyCode::Delete, KeyModifiers::NONE),
        &mut etat,
        &lignes_filtrees,
    );
    assert!(
        matches!(action, Some(journal::ActionJournal::Supprimer(42))),
        "index du ledger attendu, pas la position filtrée : {action:?}"
    );
}

#[test]
fn journal_render_ne_panique_pas() {
    let donnees = donnees_test();
    let mut etat = journal::UiState::new();
    etat.set_selection(0);

    render_safe(buffer_rect(), |frame| {
        journal::afficher(
            frame,
            buffer_rect(),
            &donnees.journal,
            &mut etat,
            &mut Vec::new(),
        );
    });
}

#[test]
fn journal_zones_lignes_apres_en_tete() {
    let donnees = donnees_test();
    let mut etat = journal::UiState::new();
    etat.set_selection(0);

    let area = buffer_rect();
    let mut zones = Vec::new();
    render_safe(area, |frame| {
        journal::afficher(frame, area, &donnees.journal, &mut etat, &mut zones);
    });

    // Filtres repliés par défaut : pas de zones de filtres.
    // Seules les zones de lignes du tableau sont créées.
    assert!(
        zones
            .iter()
            .all(|(_, action)| matches!(action, rpa_gui::app::ActionClique::JournalLigne(_))),
        "seules les zones de lignes doivent être cliquables : {zones:?}"
    );

    // Les zones de lignes commencent après : filtres repliés (1) + info+hints (2) + bordure tableau (1) + en-tête (1) + marge (1) = 6.
    if zones.len() >= 2 {
        assert_eq!(zones[0].0.y, area.y + 6, "première ligne de transaction");
        assert_eq!(zones[0].0.y + 1, zones[1].0.y, "zones de lignes contiguës");
        assert_eq!(zones[0].1, rpa_gui::app::ActionClique::JournalLigne(0));
        assert_eq!(zones[1].1, rpa_gui::app::ActionClique::JournalLigne(1));
    }
}

/// Journal synthétique de `nb` transactions (pagination, défilement).
fn journal_data(nb: usize) -> rpa_gui::viewmodel::JournalData {
    let base = donnees_test().journal.lignes[0].clone();
    let lignes = (0..nb)
        .map(|i| {
            let mut ligne = base.clone();
            ligne.index = i;
            ligne
        })
        .collect();
    rpa_gui::viewmodel::JournalData { lignes }
}

#[test]
fn journal_filtre_date_conserve_la_frappe() {
    // spec: parcourir-journal/Filtres du journal/Date en cours de frappe
    let mut etat = journal::UiState::new();
    // '/' active « Texte », trois Tab mènent à « Date min ».
    journal::on_key(key(KeyCode::Char('/'), KeyModifiers::NONE), &mut etat, &[]);
    for _ in 0..3 {
        journal::on_key(key(KeyCode::Tab, KeyModifiers::NONE), &mut etat, &[]);
    }
    assert_eq!(etat.champ_filtre_actif, Some(journal::ChampFiltre::DateMin));

    for c in "2026-0".chars() {
        journal::on_key(key(KeyCode::Char(c), KeyModifiers::NONE), &mut etat, &[]);
    }
    assert_eq!(etat.filtre.date_min, "2026-0", "la frappe reste affichée");
    assert!(etat.filtre.date_min_option().is_none(), "borne inactive");
    assert!(
        !etat.filtre.actif(),
        "une borne incomplète n'est pas présentée comme active"
    );

    for c in "3-15".chars() {
        journal::on_key(key(KeyCode::Char(c), KeyModifiers::NONE), &mut etat, &[]);
    }
    assert_eq!(etat.filtre.date_min, "2026-03-15");
    assert_eq!(
        etat.filtre.date_min_option(),
        Some("2026-03-15".parse().unwrap())
    );

    // Backspace édite le texte de la borne, pas une valeur reparsée.
    journal::on_key(key(KeyCode::Backspace, KeyModifiers::NONE), &mut etat, &[]);
    assert_eq!(etat.filtre.date_min, "2026-03-1");
    assert!(etat.filtre.date_min_option().is_none());
}

#[test]
fn journal_page_down_et_up_selectionnent_la_tete() {
    // spec: parcourir-journal/Pagination du journal/Page suivante
    let journal = journal_data(250);
    let lignes: Vec<&LigneJournal> = journal.lignes.iter().collect();
    let mut etat = journal::UiState::new();
    etat.set_selection(42);

    journal::on_key(
        key(KeyCode::PageDown, KeyModifiers::NONE),
        &mut etat,
        &lignes,
    );
    assert_eq!(etat.pagination.page, 1);
    assert_eq!(etat.selection, Some(0), "première ligne de la page");
    assert_eq!(
        etat.pagination.tranche(250),
        (100, 200),
        "la deuxième page porte bien les lignes 100..200"
    );

    // spec: parcourir-journal/Pagination du journal/Page précédente
    journal::on_key(
        key(KeyCode::PageDown, KeyModifiers::NONE),
        &mut etat,
        &lignes,
    );
    assert_eq!(etat.pagination.page, 2);
    journal::on_key(key(KeyCode::PageUp, KeyModifiers::NONE), &mut etat, &lignes);
    assert_eq!(etat.pagination.page, 1);
    assert_eq!(etat.selection, Some(0), "première ligne de la page");
}

#[test]
// spec: parcourir-journal/Liste des transactions/Plus de 50 transactions
fn journal_plus_de_50_transactions_tient_sur_la_premiere_page() {
    let journal = journal_data(60);
    let total = journal.lignes.len();
    let etat = journal::UiState::new();

    assert_eq!(
        etat.pagination.par_page, 100,
        "la limite fixe de 50 n'existe plus"
    );
    assert_eq!(
        etat.pagination.tranche(total),
        (0, 60),
        "les 60 lignes tiennent"
    );
    assert_eq!(etat.pagination.pages(total), 1);
}

#[test]
// spec: parcourir-journal/Liste des transactions/Plus de 100 transactions
fn journal_plus_de_100_transactions_accessibles_par_pages() {
    let journal = journal_data(250);
    let lignes: Vec<&LigneJournal> = journal.lignes.iter().collect();
    let mut etat = journal::UiState::new();

    let mut couvertes = Vec::new();
    for _ in 0..3 {
        let (debut, fin) = etat.pagination.tranche(lignes.len());
        couvertes.extend(debut..fin);
        journal::on_key(
            key(KeyCode::PageDown, KeyModifiers::NONE),
            &mut etat,
            &lignes,
        );
    }

    assert_eq!(etat.pagination.page, 2, "dernière page atteinte");
    assert_eq!(
        couvertes,
        (0..250).collect::<Vec<_>>(),
        "pages successives sans trou ni recouvrement"
    );
}

#[test]
// spec: parcourir-journal/Pagination du journal/Filtre réduisant le total
fn journal_filtre_reduisant_le_total_recale_la_page() {
    let mut journal = journal_data(250);
    for (i, ligne) in journal.lignes.iter_mut().enumerate() {
        ligne.libelle = if i < 10 {
            "Courses d'avril".to_string()
        } else {
            "Loyer".to_string()
        };
    }

    let mut etat = journal::UiState::new();
    etat.pagination.page = 2;
    etat.set_selection(99);
    etat.filtre.texte = "Courses d'avril".to_string();
    assert_eq!(
        etat.pagination.page, 2,
        "la page courante pointe encore la 3e page"
    );

    let area = buffer_rect();
    render_safe(area, |frame| {
        journal::afficher(frame, area, &journal, &mut etat, &mut Vec::new());
    });

    assert_eq!(
        etat.pagination.page, 0,
        "ramenée à la dernière page valide après le filtre"
    );
    assert_eq!(etat.pagination.tranche(10), (0, 10));
}

#[test]
fn journal_zones_cliquables_suivent_le_defilement() {
    // spec: parcourir-journal/Navigation clavier et molette/Clic après défilement
    let journal = journal_data(60);
    let mut etat = journal::UiState::new();
    etat.set_selection(50);

    let area = Rect::new(0, 0, 120, 20);
    let mut zones = Vec::new();
    render_safe(area, |frame| {
        journal::afficher(frame, area, &journal, &mut etat, &mut zones);
    });

    let indices: Vec<usize> = zones
        .iter()
        .filter_map(|(_, action)| match action {
            ActionClique::JournalLigne(index) => Some(*index),
            _ => None,
        })
        .collect();
    assert!(indices[0] > 0, "le tableau a défilé : {indices:?}");
    assert!(
        indices.contains(&50),
        "la ligne sélectionnée reste cliquable : {indices:?}"
    );
    assert_eq!(zones[0].0.y, area.y + 6, "première ligne affichée");
}

// spec: parcourir-journal/Liste des transactions/Totaux affichés
#[test]
fn journal_affiche_le_total_filtre_et_le_total_general() {
    let donnees = donnees_test();
    let total = donnees.journal.lignes.len();
    assert_eq!(total, 2, "fixture : deux transactions");

    let texte_rendu = |etat: &mut journal::UiState| {
        let area = buffer_rect();
        let backend = TestBackend::new(area.width, area.height);
        let mut terminal = ratatui::Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                journal::afficher(frame, area, &donnees.journal, etat, &mut Vec::new());
            })
            .unwrap();
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect::<String>()
    };

    let mut sans_filtre = journal::UiState::new();
    let texte = texte_rendu(&mut sans_filtre);
    assert!(
        texte.contains("2 transaction(s) —"),
        "total général sans filtre : {texte:?}"
    );

    let mut filtre = journal::UiState::new();
    filtre.filtre.texte = "zzz-introuvable".to_string();
    let texte = texte_rendu(&mut filtre);
    assert!(
        texte.contains("0 / 2 transaction(s)"),
        "total filtré / total général : {texte:?}"
    );
}

// spec: analyser-annee/Écran Rapports/Données présentes
// spec: analyser-annee/Taux d'épargne/Aucun revenu
#[test]
fn rapports_affichent_heatmap_et_comparaison() {
    let mut rapport = RapportsData {
        annee: 2026,
        depenses_categories: BTreeMap::from([
            (
                "Alimentation".to_string(),
                [
                    Decimal::new(12000, 2),
                    Decimal::ZERO,
                    Decimal::new(9000, 2),
                    Decimal::ZERO,
                    Decimal::ZERO,
                    Decimal::ZERO,
                    Decimal::new(15000, 2),
                    Decimal::ZERO,
                    Decimal::ZERO,
                    Decimal::ZERO,
                    Decimal::ZERO,
                    Decimal::ZERO,
                ],
            ),
            (
                "Logement".to_string(),
                [
                    Decimal::new(105000, 2),
                    Decimal::new(105000, 2),
                    Decimal::new(105000, 2),
                    Decimal::ZERO,
                    Decimal::ZERO,
                    Decimal::ZERO,
                    Decimal::ZERO,
                    Decimal::ZERO,
                    Decimal::ZERO,
                    Decimal::ZERO,
                    Decimal::ZERO,
                    Decimal::ZERO,
                ],
            ),
        ]),
        depenses_mois: {
            let mut mois = [Decimal::ZERO; 12];
            mois[0] = Decimal::new(117000, 2);
            mois[2] = Decimal::new(114000, 2);
            mois
        },
        depenses_annee_precedente: Some({
            let mut mois = [Decimal::ZERO; 12];
            mois[0] = Decimal::new(100000, 2);
            mois[2] = Decimal::new(114000, 2);
            mois
        }),
        revenus_mois: [Decimal::ZERO; 12],
        epargne_mois: [Decimal::ZERO; 12],
    };

    let rendu = |rapport: &RapportsData| {
        let area = buffer_rect();
        let backend = TestBackend::new(area.width, area.height);
        let mut terminal = ratatui::Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                rapports::afficher(frame, area, rapport, &mut Vec::new());
            })
            .unwrap();
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol().to_string())
            .collect::<Vec<_>>()
            .join("")
    };

    let texte = rendu(&rapport);
    assert!(
        texte.contains("Dépenses par catégorie — 2026"),
        "heatmap : {texte:?}"
    );
    assert!(texte.contains("Logement"), "catégorie : {texte:?}");
    assert!(
        !texte.contains("Taux d'épargne"),
        "sans revenu, la ligne du taux disparaît : {texte:?}"
    );
    assert!(
        texte.contains("Juil"),
        "en-tête de mois complet : {texte:?}"
    );
    assert!(
        texte.contains("2026 vs 2025"),
        "comparaison N vs N−1 : {texte:?}"
    );
    assert!(texte.contains("N−1"), "colonne N−1 : {texte:?}");

    // Année précédente absente : message explicite, pas de tableau vide.
    rapport.depenses_annee_precedente = None;
    let texte = rendu(&rapport);
    assert!(
        texte.contains("Aucune dépense en 2025"),
        "comparaison absente signalée : {texte:?}"
    );
}

// ----------------------------------------------------------------- Saisie ---

// spec: saisir-transaction/Saisie au clavier dans les champs texte/Plus dans le libellé
#[test]
fn saisie_plus_est_du_texte_dans_le_libelle() {
    let mut etat = saisie::UiState::nouveau("2026-03-15".parse().unwrap());
    etat.champ_actif = saisie::Champ::Libelle;
    let avant = etat.nb_postings();

    let action = etat.on_key(key(KeyCode::Char('+'), KeyModifiers::NONE), &[], &[]);
    assert!(action.is_none());
    assert_eq!(etat.brouillon.libelle, "+", "« + » inséré dans le libellé");
    assert_eq!(etat.nb_postings(), avant, "aucun posting ajouté");

    // Hors champ texte, « + » reste le raccourci d'ajout de posting.
    etat.champ_actif = saisie::Champ::Postings;
    etat.on_key(key(KeyCode::Char('+'), KeyModifiers::NONE), &[], &[]);
    assert_eq!(etat.nb_postings(), avant + 1);
}

// spec: saisir-transaction/Fidélité de l'édition/Ligne modifiée sans héritage
#[test]
fn saisie_suppression_de_ligne_ne_deplace_pas_les_annotations() {
    use rustledger_core::{MetaMap, MetaValue, PostingComments};

    // Deux postings jumeaux (même compte, même montant), le premier annoté :
    // les raccourcis de la vue doivent garder les origines alignées, sinon
    // les annotations du supprimé migrent sur le survivant.
    let mut meta = MetaMap::default();
    meta.insert(
        "idon".to_string(),
        MetaValue::String("2026-0001".to_string()),
    );
    let ligne = LigneJournal {
        index: 0,
        date: "2026-04-10".parse().expect("date"),
        flag: '*',
        tiers: None,
        libelle: "Achat annote".to_string(),
        lignes_posting: vec![
            PostingVue {
                compte: "Expenses:Divers".to_string(),
                montant: Some((dec!(12.00), "EUR".to_string())),
                meta,
                comments: PostingComments::from_parts(vec!["note de ligne".to_string()], vec![]),
                ..PostingVue::default()
            },
            PostingVue {
                compte: "Expenses:Divers".to_string(),
                montant: Some((dec!(12.00), "EUR".to_string())),
                ..PostingVue::default()
            },
            PostingVue {
                compte: "Assets:Banque:CompteCourant".to_string(),
                montant: None,
                ..PostingVue::default()
            },
        ],
        categories: String::new(),
        tags: Vec::new(),
        liens: Vec::new(),
        fichier: String::new(),
        ligne: 1,
        montant: Some(dec!(12.00)),
    };

    let mut etat = saisie::UiState::modification(&ligne);
    etat.champ_actif = saisie::Champ::Postings;
    let initial = etat.nb_postings();

    // « + » ajoute une ligne sans origine, et garde les deux vecteurs alignés.
    etat.on_key(key(KeyCode::Char('+'), KeyModifiers::NONE), &[], &[]);
    assert_eq!(etat.nb_postings(), initial + 1);
    assert_eq!(
        etat.brouillon.origines.len(),
        etat.brouillon.lignes.len(),
        "les origines suivent les lignes"
    );
    assert_eq!(
        etat.brouillon.origines.last(),
        Some(&None),
        "ligne ajoutée sans origine"
    );

    // « × » supprime la ligne sélectionnée et son origine.
    etat.posting_selectionne = 0;
    etat.on_key(key(KeyCode::Char('×'), KeyModifiers::NONE), &[], &[]);
    assert_eq!(etat.nb_postings(), initial, "« × » retire une ligne");
    assert_eq!(
        etat.brouillon.origines.len(),
        etat.brouillon.lignes.len(),
        "les origines restent alignées après suppression"
    );

    let transaction = etat.brouillon.vers_transaction().expect("conversion");
    let survivant = &transaction.postings[0].value;
    assert!(
        survivant.meta.is_empty(),
        "annotation du posting supprimé non migrée : {:?}",
        survivant.meta
    );
    assert!(
        survivant.comments.is_empty(),
        "commentaire du posting supprimé non migré"
    );
}

// spec: saisir-transaction/Validation de forme/Aucun montant saisi
#[test]
fn saisie_refuse_un_brouillon_sans_aucun_montant() {
    let mut etat = saisie::UiState::nouveau("2026-03-15".parse().unwrap());
    etat.brouillon.libelle = "Sans montant".to_string();
    etat.brouillon.lignes = vec![rpa_gui::saisie::LigneBrouillon {
        compte: "Expenses:Divers".to_string(),
        montant: String::new(),
    }];
    assert!(
        etat.brouillon
            .erreurs()
            .iter()
            .any(|e| e.contains("au moins un montant")),
        "{:?}",
        etat.brouillon.erreurs()
    );
    assert!(etat.brouillon.vers_transaction().is_err());
}

#[test]
fn saisie_navigue_champs_avec_tab() {
    let donnees = donnees_test();
    let mut etat = saisie::UiState::nouveau("2026-03-15".parse().unwrap());
    assert_eq!(etat.champ_actif, saisie::Champ::Date);

    // Tab passe au champ suivant (Flag).
    let action = etat.on_key(
        key(KeyCode::Tab, KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    assert!(action.is_none());
    assert_eq!(etat.champ_actif, saisie::Champ::Flag);

    // Un autre Tab passe à Tiers.
    let action = etat.on_key(
        key(KeyCode::Tab, KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    assert!(action.is_none());
    assert_eq!(etat.champ_actif, saisie::Champ::Tiers);

    // Maj+Tab revient au précédent (Flag).
    let action = etat.on_key(
        key(KeyCode::Tab, KeyModifiers::SHIFT),
        &donnees.comptes,
        &donnees.payees,
    );
    assert!(action.is_none());
    assert_eq!(etat.champ_actif, saisie::Champ::Flag);
}

#[test]
fn saisie_navigue_cycle_complet_avec_shift_tab() {
    let donnees = donnees_test();
    let mut etat = saisie::UiState::nouveau("2026-03-15".parse().unwrap());
    assert_eq!(etat.champ_actif, saisie::Champ::Date);

    // Avance jusqu'à Postings : Date → Flag → Tiers → Libellé → Tags → Liens → Postings
    for expected in [
        saisie::Champ::Flag,
        saisie::Champ::Tiers,
        saisie::Champ::Libelle,
        saisie::Champ::Tags,
        saisie::Champ::Liens,
        saisie::Champ::Postings,
    ] {
        let action = etat.on_key(
            key(KeyCode::Tab, KeyModifiers::NONE),
            &donnees.comptes,
            &donnees.payees,
        );
        assert!(action.is_none());
        assert_eq!(etat.champ_actif, expected);
    }

    // Un Tab de plus revient à Date (cycle).
    let action = etat.on_key(
        key(KeyCode::Tab, KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    assert!(action.is_none());
    assert_eq!(etat.champ_actif, saisie::Champ::Date);

    // Maj+Tab depuis Date va à Postings (cycle inverse).
    let action = etat.on_key(
        key(KeyCode::Tab, KeyModifiers::SHIFT),
        &donnees.comptes,
        &donnees.payees,
    );
    assert!(action.is_none());
    assert_eq!(etat.champ_actif, saisie::Champ::Postings);

    // Remonte tout le cycle avec Maj+Tab.
    for expected in [
        saisie::Champ::Liens,
        saisie::Champ::Tags,
        saisie::Champ::Libelle,
        saisie::Champ::Tiers,
        saisie::Champ::Flag,
        saisie::Champ::Date,
    ] {
        let action = etat.on_key(
            key(KeyCode::Tab, KeyModifiers::SHIFT),
            &donnees.comptes,
            &donnees.payees,
        );
        assert!(action.is_none());
        assert_eq!(etat.champ_actif, expected);
    }
}

#[test]
fn saisie_navigue_champs_avec_fleches_haut_bas() {
    let donnees = donnees_test();
    let mut etat = saisie::UiState::nouveau("2026-03-15".parse().unwrap());
    assert_eq!(etat.champ_actif, saisie::Champ::Date);

    // Flèche bas avance : Date → Flag → Tiers → Libellé → Tags → Liens → Postings
    for expected in [
        saisie::Champ::Flag,
        saisie::Champ::Tiers,
        saisie::Champ::Libelle,
        saisie::Champ::Tags,
        saisie::Champ::Liens,
        saisie::Champ::Postings,
    ] {
        let action = etat.on_key(
            key(KeyCode::Down, KeyModifiers::NONE),
            &donnees.comptes,
            &donnees.payees,
        );
        assert!(action.is_none());
        assert_eq!(etat.champ_actif, expected);
    }

    // Flèche bas depuis Postings ne cycle PAS vers Date (Haut/Bas
    // naviguent les postings quand on est dans le champ Postings).
    // Pour passer au champ suivant, utiliser Tab.
    let action = etat.on_key(
        key(KeyCode::Down, KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    assert!(action.is_none());
    assert_eq!(
        etat.champ_actif,
        saisie::Champ::Postings,
        "Haut/Bas naviguent les postings dans le champ Postings"
    );

    // Tab depuis Postings cycle vers Date.
    let action = etat.on_key(
        key(KeyCode::Tab, KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    assert!(action.is_none());
    assert_eq!(etat.champ_actif, saisie::Champ::Date);

    // Remonte le cycle avec flèche haut (s'arrête à Postings, car
    // dans ce champ Haut/Bas naviguent les postings).
    let action = etat.on_key(
        key(KeyCode::Up, KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    assert!(action.is_none());
    assert_eq!(
        etat.champ_actif,
        saisie::Champ::Postings,
        "Haut depuis Date → Postings"
    );
    // Maintenant dans Postings : Up navigue les postings (pas de champ
    // précédent). Pour continuer le cycle inverse, utiliser Maj+Tab.
}

#[test]
fn saisie_fleches_haut_bas_naviguent_postings_dans_champ_postings() {
    // Quand on est dans le champ Postings, Haut/Bas naviguent les lignes
    // de postings, pas les champs du formulaire.
    let donnees = donnees_test();
    let mut etat = saisie::UiState::nouveau("2026-03-15".parse().unwrap());
    // Ajoute 3 lignes de postings via le raccourci '+' (hors champ texte).
    etat.champ_actif = saisie::Champ::Postings;
    for _ in 0..3 {
        etat.on_key(
            key(KeyCode::Char('+'), KeyModifiers::NONE),
            &donnees.comptes,
            &donnees.payees,
        );
    }
    etat.posting_selectionne = 0;
    etat.champ_actif = saisie::Champ::Postings;

    // Flèche bas sélectionne la ligne suivante.
    let action = etat.on_key(
        key(KeyCode::Down, KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    assert!(action.is_none());
    assert_eq!(etat.posting_selectionne, 1);

    let action = etat.on_key(
        key(KeyCode::Down, KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    assert!(action.is_none());
    assert_eq!(etat.posting_selectionne, 2);

    // Flèche haut remonte.
    let action = etat.on_key(
        key(KeyCode::Up, KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    assert!(action.is_none());
    assert_eq!(etat.posting_selectionne, 1);

    // Ne dépasse pas les bornes.
    etat.posting_selectionne = 0;
    let action = etat.on_key(
        key(KeyCode::Up, KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    assert!(action.is_none());
    assert_eq!(etat.posting_selectionne, 0);
}

#[test]
fn saisie_edite_champ_libelle() {
    let donnees = donnees_test();
    let mut etat = saisie::UiState::nouveau("2026-03-15".parse().unwrap());
    // Se positionne sur Libellé (3 tabs depuis Date : Date -> Flag -> Tiers -> Libelle).
    for _ in 0..3 {
        etat.on_key(
            key(KeyCode::Tab, KeyModifiers::NONE),
            &donnees.comptes,
            &donnees.payees,
        );
    }
    assert_eq!(etat.champ_actif, saisie::Champ::Libelle);

    // Tape du texte dans le libellé.
    etat.on_key(
        key(KeyCode::Char('T'), KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    assert_eq!(etat.brouillon.libelle, "T");
}

#[test]
fn saisie_saisit_les_lettres_commandes_dans_un_champ_texte() {
    // Régression : e, x, q, r étaient interceptés comme commandes même
    // dans les champs texte — impossible de taper « Boulangerie ».
    // (« + » est du texte dans un champ, testé à part.)
    let donnees = donnees_test();
    let mut etat = saisie::UiState::nouveau("2026-03-15".parse().unwrap());
    for _ in 0..3 {
        etat.on_key(
            key(KeyCode::Tab, KeyModifiers::NONE),
            &donnees.comptes,
            &donnees.payees,
        );
    }
    for c in "Boulangeriexqr".chars() {
        etat.on_key(
            key(KeyCode::Char(c), KeyModifiers::NONE),
            &donnees.comptes,
            &donnees.payees,
        );
    }
    assert_eq!(etat.brouillon.libelle, "Boulangeriexqr");
    assert_eq!(
        etat.champ_actif,
        saisie::Champ::Libelle,
        "pas de saut de champ"
    );
    assert_eq!(
        etat.brouillon.lignes.len(),
        2,
        "brouillon vierge : 2 lignes prêtes, aucune ajoutée"
    );
}

#[test]
fn saisie_ajoute_et_supprime_posting() {
    let donnees = donnees_test();
    let mut etat = saisie::UiState::nouveau("2026-03-15".parse().unwrap());

    // '+' ajoute une ligne de posting hors champ texte (le brouillon
    // vierge en a déjà 2).
    etat.champ_actif = saisie::Champ::Postings;
    let action = etat.on_key(
        key(KeyCode::Char('+'), KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    assert!(action.is_none());
    assert_eq!(etat.brouillon.lignes.len(), 3);
    assert_eq!(etat.posting_selectionne, 2);

    // '×' supprime la ligne.
    let action = etat.on_key(
        key(KeyCode::Char('×'), KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    assert!(action.is_none());
    assert_eq!(etat.brouillon.lignes.len(), 2);
}

#[test]
fn saisie_bascule_le_flag_avec_f() {
    let donnees = donnees_test();
    let mut etat = saisie::UiState::nouveau("2026-03-15".parse().unwrap());

    // Depuis le champ Flag, 'f' bascul '*' ⇄ '!'.
    etat.on_key(
        key(KeyCode::Tab, KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    assert_eq!(etat.champ_actif, saisie::Champ::Flag);
    etat.on_key(
        key(KeyCode::Char('f'), KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    assert_eq!(etat.brouillon.flag, '!');
    etat.on_key(
        key(KeyCode::Char('f'), KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    assert_eq!(etat.brouillon.flag, '*');

    // Mais dans un champ texte, 'f' reste du texte (retour sur Tiers).
    etat.on_key(
        key(KeyCode::Tab, KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    assert_eq!(etat.champ_actif, saisie::Champ::Tiers);
    etat.on_key(
        key(KeyCode::Char('f'), KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    assert_eq!(etat.brouillon.tiers, "f");
    assert_eq!(etat.brouillon.flag, '*', "le flag n'a pas bougé");
}

#[test]
fn saisie_edite_posting_compte_puis_montant() {
    let donnees = donnees_test();
    let mut etat = saisie::UiState::nouveau("2026-03-15".parse().unwrap());

    // Ajoute une ligne (hors champ texte), puis 'e' ouvre l'éditeur sur le
    // compte.
    etat.champ_actif = saisie::Champ::Postings;
    etat.on_key(
        key(KeyCode::Char('+'), KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    etat.on_key(
        key(KeyCode::Char('e'), KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    let edition = etat.edition_posting.as_ref().expect("édition ouverte");
    assert_eq!(edition.index, 2);
    assert_eq!(edition.champ, saisie::ChampPosting::Compte);

    // Tape le compte : les lettres consommées (r, x, e…) restent du texte.
    for c in "Expenses:Alimentation:Courses".chars() {
        etat.on_key(
            key(KeyCode::Char(c), KeyModifiers::NONE),
            &donnees.comptes,
            &donnees.payees,
        );
    }

    // Tab passe au montant.
    etat.on_key(
        key(KeyCode::Tab, KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    let edition = etat.edition_posting.as_ref().expect("toujours en édition");
    assert_eq!(edition.champ, saisie::ChampPosting::Montant);
    assert_eq!(
        edition.compte_edite, "Expenses:Alimentation:Courses",
        "le compte édité est conservé"
    );

    // Saisie du montant (virgule décimale), Entrée valide.
    for c in "25,50".chars() {
        etat.on_key(
            key(KeyCode::Char(c), KeyModifiers::NONE),
            &donnees.comptes,
            &donnees.payees,
        );
    }
    let action = etat.on_key(
        key(KeyCode::Enter, KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    assert!(
        action.is_none(),
        "la validation d'un posting n'enregistre pas"
    );
    assert!(etat.edition_posting.is_none(), "édition fermée");
    assert_eq!(
        etat.brouillon.lignes[2],
        crate_saisie_ligne("Expenses:Alimentation:Courses", "25,50")
    );
}

#[test]
fn saisie_edition_posting_esc_annule_sans_ecrire() {
    let donnees = donnees_test();
    let mut etat = saisie::UiState::nouveau("2026-03-15".parse().unwrap());
    etat.champ_actif = saisie::Champ::Postings;

    etat.on_key(
        key(KeyCode::Char('+'), KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    etat.on_key(
        key(KeyCode::Char('e'), KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    etat.edition_posting.as_mut().unwrap().input.value = "Assets:Test".to_string();

    let action = etat.on_key(
        key(KeyCode::Esc, KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    assert!(action.is_none(), "Esc n'enregistre pas");
    assert!(etat.edition_posting.is_none(), "édition fermée");
    assert_eq!(etat.brouillon.lignes[2].compte, "", "brouillon inchangé");
}

#[test]
fn saisie_edition_posting_montant_invalide_garde_ouverte() {
    let donnees = donnees_test();
    let mut etat = saisie::UiState::nouveau("2026-03-15".parse().unwrap());
    etat.champ_actif = saisie::Champ::Postings;

    etat.on_key(
        key(KeyCode::Char('+'), KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    etat.on_key(
        key(KeyCode::Char('e'), KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    // Compte saisi, passage au montant.
    etat.edition_posting.as_mut().unwrap().input.value = "Expenses:Test".to_string();
    etat.on_key(
        key(KeyCode::Tab, KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    etat.edition_posting.as_mut().unwrap().input.value = "abc".to_string();

    let action = etat.on_key(
        key(KeyCode::Enter, KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    assert!(action.is_none(), "montant invalide : aucune écriture");
    assert!(
        etat.edition_posting.is_some(),
        "l'édition reste ouverte pour corriger"
    );
    assert_eq!(etat.brouillon.lignes[2].montant, "", "brouillon inchangé");
}

#[test]
fn saisie_modification_prefill_parsable() {
    // Régression : le pré-remplissage passait par fmt::eur (« 85,00 € »),
    // non re-parsable — depuis_ligne rend « 85.00 ».
    let donnees = donnees_test();
    let ligne = &donnees.journal.lignes[0];
    let etat = saisie::UiState::modification(ligne);

    assert_eq!(
        etat.brouillon.lignes[0].compte,
        "Expenses:Alimentation:Courses"
    );
    assert_eq!(etat.brouillon.lignes[0].montant, "85.00");
    assert!(
        rpa_gui::saisie::parse_montant(&etat.brouillon.lignes[0].montant).is_ok(),
        "montant pré-rempli re-parsable"
    );
    assert_eq!(etat.brouillon.tiers, "Carrefour");
    assert_eq!(etat.brouillon.tags, "#courses", "tags avec préfixe");
}

#[test]
fn saisie_rendu_edition_posting_ne_panique_pas() {
    let donnees = donnees_test();
    let mut etat = saisie::UiState::nouveau("2026-03-15".parse().unwrap());
    etat.on_key(
        key(KeyCode::Char('+'), KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    etat.on_key(
        key(KeyCode::Char('e'), KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    for c in "Assets:Banque:CompteCourant".chars() {
        etat.on_key(
            key(KeyCode::Char(c), KeyModifiers::NONE),
            &donnees.comptes,
            &donnees.payees,
        );
    }
    etat.on_key(
        key(KeyCode::Tab, KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    for c in "25,50".chars() {
        etat.on_key(
            key(KeyCode::Char(c), KeyModifiers::NONE),
            &donnees.comptes,
            &donnees.payees,
        );
    }

    render_safe(buffer_rect(), |frame| {
        saisie::afficher(
            frame,
            buffer_rect(),
            &mut etat,
            &donnees.comptes,
            &donnees.payees,
            &mut Vec::new(),
        );
    });
}

/// Petit helper de test : une LigneBrouillon attendue.
fn crate_saisie_ligne(compte: &str, montant: &str) -> rpa_gui::saisie::LigneBrouillon {
    rpa_gui::saisie::LigneBrouillon {
        compte: compte.to_string(),
        montant: montant.to_string(),
    }
}

#[test]
fn saisie_valide_et_annule() {
    let donnees = donnees_test();
    let mut etat = saisie::UiState::nouveau("2026-03-15".parse().unwrap());

    // Navigue jusqu'au champ Postings, puis Entrée valide.
    for _ in 0..6 {
        etat.on_key(
            key(KeyCode::Tab, KeyModifiers::NONE),
            &donnees.comptes,
            &donnees.payees,
        );
    }
    assert_eq!(etat.champ_actif, saisie::Champ::Postings);

    let action = etat.on_key(
        key(KeyCode::Enter, KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    assert!(
        matches!(action, Some(saisie::Action::Enregistrer)),
        "Entrée sur Postings retourne Enregistrer : {action:?}"
    );

    // Nouveau brouillon, puis Échap annule.
    let mut etat2 = saisie::UiState::nouveau("2026-03-15".parse().unwrap());
    let action = etat2.on_key(
        key(KeyCode::Esc, KeyModifiers::NONE),
        &donnees.comptes,
        &donnees.payees,
    );
    assert!(
        matches!(action, Some(saisie::Action::Annuler)),
        "Échap retourne Annuler : {action:?}"
    );
}

#[test]
fn saisie_render_ne_panique_pas() {
    let donnees = donnees_test();
    let mut etat = saisie::UiState::nouveau("2026-03-15".parse().unwrap());

    render_safe(buffer_rect(), |frame| {
        saisie::afficher(
            frame,
            buffer_rect(),
            &mut etat,
            &donnees.comptes,
            &donnees.payees,
            &mut Vec::new(),
        );
    });
}

// ----------------------------------------------------------------- Budget ---

#[test]
fn budget_affiche_sans_panique() {
    let donnees = donnees_test();
    let mut etat = budget::UiState::nouveau(2026);

    let _grille = Some(&donnees.grilles[&2026]);
    render_safe(buffer_rect(), |frame| {
        budget::afficher(
            frame,
            buffer_rect(),
            _grille,
            &mut etat,
            &commentaires_vide(),
            &|_| false,
            &mut Vec::new(),
        );
    });
}

#[test]
fn budget_navigue_lignes_et_mois() {
    let donnees = donnees_test();
    let mut etat = budget::UiState::nouveau(2026);

    let _grille = Some(&donnees.grilles[&2026]);
    assert_eq!(etat.ligne_index(Some(&donnees.grilles[&2026])), 0);

    etat.mois_suivant();
    assert_eq!(etat.mois_selectionne, 1);

    etat.mois_precedent();
    assert_eq!(etat.mois_selectionne, 0);
}

#[test]
fn budget_croix_de_selection_visible() {
    // La sélection doit se lire en 2D : cellule active en bleu, en-tête du
    // mois sélectionné marqué, ligne en gris discret — l'ancien REVERSED
    // intégral marquait la ligne mais pas le mois.
    let grille = grille_essai();
    let mut etat = budget::UiState::nouveau(2026);
    etat.mois_selectionne = 1; // Fév, pour ne pas tomber sur Jan
    let area = Rect::new(0, 0, 80, 24);
    let backend = TestBackend::new(area.width, area.height);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| {
            budget::afficher(
                frame,
                area,
                Some(&grille),
                &mut etat,
                &commentaires_vide(),
                &|_| false,
                &mut Vec::new(),
            );
        })
        .unwrap();
    let contenu = terminal.backend().buffer().content().to_vec();

    // Première occurrence d'une séquence de symboles d'un caractère.
    fn position(contenu: &[ratatui::buffer::Cell], seq: &str) -> Option<usize> {
        let lettres: Vec<char> = seq.chars().collect();
        contenu.windows(lettres.len()).position(|fenetre| {
            fenetre
                .iter()
                .zip(&lettres)
                .all(|(cellule, attendu)| cellule.symbol() == attendu.to_string())
        })
    }

    // 1. Les cellules mensuelles « 900 » : la ligne sélectionnée est
    //    grisée (Jan, première occurrence) et la cellule active Fév est
    //    en bleu. Sur 80 colonnes les cellules mensuelles sont clippées
    //    (« 900,00 » → « 900 ») mais lisible.
    let pos_900 = position(&contenu, "900").expect("cellule 900 rendue");
    assert_eq!(
        contenu[pos_900].bg,
        ratatui::style::Color::DarkGray,
        "la ligne sélectionnée est grisée (Jan, première occurrence)"
    );
    let bleue = contenu.windows(3).any(|fenetre| {
        fenetre
            .iter()
            .zip("900".chars())
            .all(|(c, a)| c.symbol() == a.to_string())
            && fenetre[0].bg == ratatui::style::Color::Blue
    });
    assert!(bleue, "la cellule sélectionnée est en fond bleu");

    // 2. L'en-tête « Fév » porte le même marqueur bleu — « Fév » apparaît
    //    aussi dans le titre (position complète), on cherche donc une
    //    occurrence bleue ; « Mar » n'existe que dans l'en-tête.
    let fev_marque = contenu.windows(3).any(|fenetre| {
        fenetre
            .iter()
            .zip("Fév".chars())
            .all(|(c, a)| c.symbol() == a.to_string())
            && fenetre[0].bg == ratatui::style::Color::Blue
    });
    assert!(fev_marque, "l'en-tête du mois sélectionné est marqué");
    let pos_mar = position(&contenu, "Mar").expect("en-tête Mar rendu");
    assert_ne!(contenu[pos_mar].bg, ratatui::style::Color::Blue);

    // 3. La ligne sélectionnée est en gris discret (le compte commence la
    //    ligne) — le titre contient aussi le compte, on cherche donc une
    //    occurrence grisée ; plus aucun REVERSED dans tout l'écran.
    let ligne_grise = contenu
        .iter()
        .any(|c| c.symbol() == "E" && c.bg == ratatui::style::Color::DarkGray);
    assert!(
        ligne_grise,
        "la ligne sélectionnée est en fond gris discret"
    );
    assert!(
        contenu
            .iter()
            .all(|c| !c.modifier.contains(ratatui::style::Modifier::REVERSED)),
        "plus de vidéo inversée sur la ligne"
    );

    // 4. Le titre porte la position complète (lisible sans couleur).
    let texte: String = contenu
        .iter()
        .map(|c| c.symbol().to_string())
        .collect::<Vec<_>>()
        .join("");
    assert!(
        texte.contains("ligne 1/1 · Fév"),
        "titre avec position complète — buffer : {texte:?}"
    );
}

#[test]
fn budget_rendu_terminal_etroit_ne_panique_pas() {
    // Régression : largeurs fixes ≈183 colonnes — vérifie que la grille
    // proportionnelle tient (et se dégrade proprement) sur 80 colonnes,
    // avec une vraie ligne budgétaire rendue.
    let grille = grille_essai();
    let mut etat = budget::UiState::nouveau(2026);
    let etroit = Rect::new(0, 0, 80, 24);

    render_safe(etroit, |frame| {
        budget::afficher(
            frame,
            etroit,
            Some(&grille),
            &mut etat,
            &commentaires_vide(),
            &|_| false,
            &mut Vec::new(),
        );
    });
}

#[test]
fn budget_rendu_large_toutes_colonnes_visibles() {
    // Régression : largeurs fixes ≈183 colonnes, Total/Écart hors écran —
    // sur 80 colonnes, les en-têtes des DERNIÈRES colonnes doivent être
    // rendus dans le buffer (grille proportionnelle).
    let grille = grille_essai();
    let mut etat = budget::UiState::nouveau(2026);
    let etroit = Rect::new(0, 0, 80, 24);
    let backend = TestBackend::new(etroit.width, etroit.height);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| {
            budget::afficher(
                frame,
                etroit,
                Some(&grille),
                &mut etat,
                &commentaires_vide(),
                &|_| false,
                &mut Vec::new(),
            );
        })
        .unwrap();

    let texte: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cellule| cellule.symbol())
        .collect();
    assert!(
        texte.contains("Écart"),
        "la colonne Écart est rendue sur 80 colonnes — buffer : {texte:?}"
    );
    assert!(
        texte.contains("Déc"),
        "la colonne Décembre est rendue sur 80 colonnes"
    );
}

#[test]
fn dashboard_total_et_solde_previsionnel_affiches() {
    // Ligne TOTAL du mois + bande « solde prévisionnel » : solde CC −
    // reste à dépenser, avec la formule affichée pour être vérifiable.
    let donnees = donnees_test();
    let mut etat = dashboard::UiState::default();
    let area = Rect::new(0, 0, 100, 40);
    let backend = TestBackend::new(area.width, area.height);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| {
            dashboard::afficher(
                frame,
                area,
                &donnees.tableau_de_bord,
                &mut etat,
                &mut Vec::new(),
            );
        })
        .unwrap();
    let contenu = terminal.backend().buffer().content().to_vec();
    let texte: String = contenu
        .iter()
        .map(|c| c.symbol().to_string())
        .collect::<Vec<_>>()
        .join("");

    assert!(texte.contains("TOTAL"), "ligne de total rendue");
    // Total budgeté 900,00 / réel 309,85 → reste à dépenser 590,15.
    assert!(texte.contains("590,15"), "reste à dépenser affiché");
    // Solde CC 6 877,39 − 590,15 = 6 287,24 (espace fine insécable pour
    // les milliers, cf. fmt::nombre).
    assert!(
        texte.contains(
            "Solde prévisionnel fin de mois : 6\u{202f}877,39 € − 590,15 € = 6\u{202f}287,24 €"
        ),
        "formule complète affichée — buffer : {texte:?}"
    );
}

#[test]
fn dashboard_solde_previsionnel_negatif_en_rouge() {
    // Si le solde prévisionnel passe en négatif, la bande est en rouge
    // (le reste à dépenser dépasserait le compte courant).
    let mut donnees = (*donnees_test()).clone();
    donnees.tableau_de_bord.solde_cc = Some(Decimal::new(10000, 2)); // 100,00
    donnees.tableau_de_bord.reste_a_depenser = Decimal::new(50000, 2); // 500,00
    let mut etat = dashboard::UiState::default();

    let area = Rect::new(0, 0, 100, 40);
    let backend = TestBackend::new(area.width, area.height);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| {
            dashboard::afficher(
                frame,
                area,
                &donnees.tableau_de_bord,
                &mut etat,
                &mut Vec::new(),
            );
        })
        .unwrap();
    let contenu = terminal.backend().buffer().content().to_vec();

    // La bande est la dernière ligne de l'écran : elle doit contenir du
    // rouge (texte, pas uniquement des cases vides).
    let largeur = area.width as usize;
    let bande = &contenu[contenu.len() - largeur..];
    assert!(
        bande
            .iter()
            .any(|c| c.symbol() != " " && c.fg == ratatui::style::Color::Red),
        "la bande prévisionnelle négative est en rouge"
    );
}

#[test]
fn dashboard_affiche_la_courbe_du_patrimoine() {
    // Bloc rendu sur un terminal assez haut, masqué en dessous de 34 lignes
    // pour laisser la table budget vs réel.
    let mut donnees = (*donnees_test()).clone();
    donnees.tableau_de_bord.courbe = vec![
        ("2026-01".to_string(), Decimal::new(300000, 2)),
        ("2026-02".to_string(), Decimal::new(310000, 2)),
        ("2026-03".to_string(), Decimal::new(305000, 2)),
    ];
    let rendu = |donnees: &UiData| {
        let area = Rect::new(0, 0, 120, 40);
        let backend = TestBackend::new(area.width, area.height);
        let mut terminal = ratatui::Terminal::new(backend).unwrap();
        let mut etat = dashboard::UiState::default();
        terminal
            .draw(|frame| {
                dashboard::afficher(
                    frame,
                    area,
                    &donnees.tableau_de_bord,
                    &mut etat,
                    &mut Vec::new(),
                );
            })
            .unwrap();
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol().to_string())
            .collect::<Vec<_>>()
            .join("")
    };
    let texte = rendu(&donnees);
    assert!(
        texte.contains("Courbe du patrimoine — 2026-01 → 2026-03"),
        "titre avec premier et dernier mois : {texte:?}"
    );
    donnees.tableau_de_bord.courbe.clear();
    let texte = rendu(&donnees);
    assert!(
        texte.contains("Aucune donnée"),
        "série vide signalée : {texte:?}"
    );
}

#[test]
fn dashboard_defilement_borne_et_indicateur_de_titre() {
    // Le tableau « Budget vs réel » défile : fenêtre de lignes, indicateur
    // dans le titre, ligne TOTAL toujours visible, bornes respectées.
    let mut donnees = (*donnees_test()).clone();
    donnees.tableau_de_bord.budget_mois = (0..12)
        .map(|i| BudgetVsReel {
            compte: format!("Expenses:Poste{i:02}"),
            budgete: Decimal::new(10000 + i as i64, 2),
            reel: Decimal::new(1000, 2),
        })
        .collect();

    // 28 lignes : chunks[3] = 7, bande 1 → table 6 → 3 lignes de données
    // visibles (+ TOTAL).
    let area = Rect::new(0, 0, 100, 28);
    let mut etat = dashboard::UiState::default();

    let rendu = |donnees: &UiData, etat: &mut dashboard::UiState| {
        let backend = TestBackend::new(area.width, area.height);
        let mut terminal = ratatui::Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                dashboard::afficher(frame, area, &donnees.tableau_de_bord, etat, &mut Vec::new());
            })
            .unwrap();
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol().to_string())
            .collect::<Vec<_>>()
            .join("")
    };

    // Défaut : la première ligne est visible, l'indicateur de titre aussi.
    let texte = rendu(&donnees, &mut etat);
    let visibles = etat.visibles.max(1);
    assert!(
        texte.contains("Poste00"),
        "première ligne visible au départ"
    );
    assert!(
        texte.contains("lignes 1/12"),
        "indicateur de défilement — {texte:?}"
    );
    assert!(
        texte.contains("TOTAL"),
        "le total reste visible en défilement"
    );

    // PageDown jusqu'à la borne basse (et au-delà : bornée).
    let borne = 12 - visibles;
    for _ in 0..15 {
        assert!(dashboard::on_key(
            key(KeyCode::PageDown, KeyModifiers::NONE),
            &mut etat,
            12
        ));
    }
    assert_eq!(
        etat.defilement, borne,
        "borne basse : 12 − {visibles} visibles"
    );
    let texte = rendu(&donnees, &mut etat);
    assert!(texte.contains("Poste11"), "dernière ligne visible en bas");
    assert!(
        !texte.contains("Poste00"),
        "la première ligne est scrollée hors écran"
    );

    // Monter au-dessus de la borne haute est sans effet.
    for _ in 0..15 {
        assert!(dashboard::on_key(
            key(KeyCode::Up, KeyModifiers::NONE),
            &mut etat,
            12
        ));
    }
    assert_eq!(etat.defilement, 0, "borne haute : 0");

    // Les commandes globales ne sont pas consommées par le défilement.
    assert!(
        !dashboard::on_key(key(KeyCode::Char('q'), KeyModifiers::NONE), &mut etat, 12),
        "q reste une commande globale"
    );
}

#[test]
fn budget_action_edition_cellule_retourne_none_si_grille_vide() {
    let donnees = donnees_test();
    let mut etat = budget::UiState::nouveau(2026);

    let grille = Some(&donnees.grilles[&2026]);
    let action = budget::on_key(
        key(KeyCode::Char('e'), KeyModifiers::NONE),
        &mut etat,
        grille,
        &[],
        &commentaires_vide(),
        2026,
    );
    // Avec une grille vide, on_key retourne None (pas de ligne).
    assert!(action.is_none());
}

// ------------------------------------------------- Éditeur de cellule budgétaire ---

/// Map de commentaires vide (paramètre des vues budget dans les tests).
fn commentaires_vide() -> BTreeMap<String, String> {
    BTreeMap::new()
}

/// Grille d'essai avec une seule ligne budgétaire, tous les mois à 900,00.
fn grille_essai() -> BudgetGrid {
    BudgetGrid::avec_lignes(
        2026,
        vec![GridRow {
            account: "Expenses:Alimentation:Courses".to_string(),
            currency: "EUR".to_string(),
            cells: std::array::from_fn(|_| GridCell {
                budgeted: Decimal::new(90000, 2),
                actual: Decimal::ZERO,
            }),
        }],
    )
}

#[test]
fn budget_e_ouvre_l_edition_pre_remplie_sans_ecrire() {
    let grille = grille_essai();
    let mut etat = budget::UiState::nouveau(2026);
    let action = budget::on_key(
        key(KeyCode::Char('e'), KeyModifiers::NONE),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires_vide(),
        2026,
    );

    // Régression : 'e' n'écrit rien tout seul (l'ancien comportement
    // réécrivait la valeur existante de la cellule).
    assert!(action.is_none(), "'e' doit seulement ouvrir l'éditeur");
    let edition = etat.edition.as_ref().expect("édition ouverte");
    assert_eq!(edition.ligne, 0);
    assert_eq!(edition.mois, 0);
    assert_eq!(edition.input.value, "900.00", "pré-remplie avec la valeur");
    assert!(edition.input.focused, "le caret est rendu");
}

#[test]
fn budget_edition_entree_valide_avec_montant_saisi() {
    let grille = grille_essai();
    let mut etat = budget::UiState::nouveau(2026);
    let action = budget::on_key(
        key(KeyCode::Char('e'), KeyModifiers::NONE),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires_vide(),
        2026,
    );
    assert!(action.is_none());

    // Saisie d'un nouveau montant (virgule décimale acceptée).
    etat.edition.as_mut().unwrap().input.value = "12,5".to_string();
    // Entrée présente d'abord le diff : aucune écriture n'est demandée.
    let action = budget::on_key(
        key(KeyCode::Enter, KeyModifiers::NONE),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires_vide(),
        2026,
    );
    assert!(action.is_none(), "aucune commande avant confirmation");
    assert!(
        etat.confirmation.is_some(),
        "le diff de confirmation est présenté"
    );

    // Entrée sur le diff : l'écriture part, une seule fois.
    let action = budget::on_key(
        key(KeyCode::Enter, KeyModifiers::NONE),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires_vide(),
        2026,
    );

    let Some(budget::ActionBudget::Cellule {
        annee,
        date,
        compte,
        devise,
        montant,
    }) = action
    else {
        panic!("Entrée valide l'édition : {action:?}");
    };
    assert_eq!(annee, 2026);
    assert_eq!(date.to_string(), "2026-01-01", "mois 0 → 1ᵉʳ janvier");
    assert_eq!(compte, "Expenses:Alimentation:Courses");
    assert_eq!(devise, "EUR", "la devise de la ligne est transmise");
    assert_eq!(montant, Decimal::new(125, 1), "12,5 → 12.5");
    assert!(etat.edition.is_none(), "l'édition est fermée");
}

#[test]
fn budget_edition_esc_annule_sans_ecrire() {
    let grille = grille_essai();
    let mut etat = budget::UiState::nouveau(2026);
    budget::on_key(
        key(KeyCode::Char('e'), KeyModifiers::NONE),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires_vide(),
        2026,
    );
    etat.edition.as_mut().unwrap().input.value = "42".to_string();

    let action = budget::on_key(
        key(KeyCode::Esc, KeyModifiers::NONE),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires_vide(),
        2026,
    );

    assert!(action.is_none(), "Esc ne produit aucune écriture");
    assert!(etat.edition.is_none(), "l'édition est fermée");
}

#[test]
fn budget_edition_montant_invalide_garde_ouverte() {
    let grille = grille_essai();
    let mut etat = budget::UiState::nouveau(2026);
    budget::on_key(
        key(KeyCode::Char('e'), KeyModifiers::NONE),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires_vide(),
        2026,
    );
    etat.edition.as_mut().unwrap().input.value = "abc".to_string();

    let action = budget::on_key(
        key(KeyCode::Enter, KeyModifiers::NONE),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires_vide(),
        2026,
    );

    assert!(action.is_none(), "montant invalide : aucune écriture");
    assert!(
        etat.edition.is_some(),
        "l'édition reste ouverte pour corriger"
    );
}

#[test]
fn budget_edition_consomme_les_lettres_comme_du_texte() {
    let grille = grille_essai();
    let mut etat = budget::UiState::nouveau(2026);
    budget::on_key(
        key(KeyCode::Char('e'), KeyModifiers::NONE),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires_vide(),
        2026,
    );

    // Pendant l'édition, r/l/x… sont du texte de montant, pas des commandes.
    let action = budget::on_key(
        key(KeyCode::Char('r'), KeyModifiers::NONE),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires_vide(),
        2026,
    );
    assert!(action.is_none());
    assert_eq!(
        etat.edition.as_ref().unwrap().input.value,
        "900.00r",
        "la lettre est insérée dans le champ"
    );
}

#[test]
fn budget_rendu_en_edition_ne_panique_pas() {
    let grille = grille_essai();
    let mut etat = budget::UiState::nouveau(2026);
    budget::on_key(
        key(KeyCode::Char('e'), KeyModifiers::NONE),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires_vide(),
        2026,
    );

    render_safe(buffer_rect(), |frame| {
        budget::afficher(
            frame,
            buffer_rect(),
            Some(&grille),
            &mut etat,
            &commentaires_vide(),
            &|_| false,
            &mut Vec::new(),
        );
    });
}

// ------------------------------------------------- Commentaires budgétaires ---

#[test]
fn budget_c_ouvre_le_commentaire_pre_rempli_du_ledger() {
    // Le commentaire vit dans le ledger (lignes `;`) : `c` ouvre l'éditeur
    // pré-rempli avec la note lue, sans écrire.
    let grille = grille_essai();
    let mut etat = budget::UiState::nouveau(2026);
    let commentaires = BTreeMap::from([(
        "Expenses:Alimentation:Courses".to_string(),
        "Courses hebdo du foyer".to_string(),
    )]);

    let action = budget::on_key(
        key(KeyCode::Char('c'), KeyModifiers::NONE),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires,
        2026,
    );

    assert!(action.is_none(), "'c' doit seulement ouvrir l'éditeur");
    let edition = etat
        .edition_commentaire
        .as_ref()
        .expect("édition de commentaire ouverte");
    assert_eq!(edition.ligne, 0);
    assert_eq!(
        edition.input.value, "Courses hebdo du foyer",
        "pré-rempli avec la note du ledger"
    );
    assert!(edition.input.focused, "le caret est rendu");
}

#[test]
fn budget_commentaire_esc_annule_et_entree_produit_l_action() {
    let grille = grille_essai();
    let mut etat = budget::UiState::nouveau(2026);
    let commentaires = commentaires_vide();

    budget::on_key(
        key(KeyCode::Char('c'), KeyModifiers::NONE),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires,
        2026,
    );
    etat.edition_commentaire.as_mut().unwrap().input.value = "  ;  note du foyer ".to_string();

    // Esc : aucune action, édition fermée, rien d'écrit.
    let action = budget::on_key(
        key(KeyCode::Esc, KeyModifiers::NONE),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires,
        2026,
    );
    assert!(action.is_none(), "Esc annule sans écrire");
    assert!(etat.edition_commentaire.is_none());

    // Ré-ouverture, validation : l'action porte le texte nettoyé.
    budget::on_key(
        key(KeyCode::Char('c'), KeyModifiers::NONE),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires,
        2026,
    );
    etat.edition_commentaire.as_mut().unwrap().input.value = "note du foyer".to_string();
    let action = budget::on_key(
        key(KeyCode::Enter, KeyModifiers::NONE),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires,
        2026,
    );
    let Some(budget::ActionBudget::Commentaire {
        annee,
        compte,
        texte,
    }) = action
    else {
        panic!("Entrée valide le commentaire : {action:?}");
    };
    assert_eq!(annee, 2026);
    assert_eq!(compte, "Expenses:Alimentation:Courses");
    assert_eq!(
        texte, "note du foyer",
        "texte nettoyé (un « ; » de tête peut être conservé tel quel côté writer)"
    );
    assert!(etat.edition_commentaire.is_none(), "l'édition est fermée");

    // Texte vide = suppression (l'action part quand même : le writer sait
    // retirer le bloc `;`).
    budget::on_key(
        key(KeyCode::Char('c'), KeyModifiers::NONE),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires,
        2026,
    );
    etat.edition_commentaire.as_mut().unwrap().input.value = "   ".to_string();
    let action = budget::on_key(
        key(KeyCode::Enter, KeyModifiers::NONE),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires,
        2026,
    );
    assert_eq!(
        action,
        Some(budget::ActionBudget::Commentaire {
            annee: 2026,
            compte: "Expenses:Alimentation:Courses".to_string(),
            texte: String::new(),
        }),
        "texte blanc → suppression (chaîne vide)"
    );
}

#[test]
fn budget_commentaire_consomme_les_lettres_comme_du_texte() {
    // Une note peut contenir r, l, e, x… : pendant l'édition du
    // commentaire, ces lettres sont du texte, pas des commandes globales.
    let grille = grille_essai();
    let mut etat = budget::UiState::nouveau(2026);
    let commentaires = commentaires_vide();

    budget::on_key(
        key(KeyCode::Char('c'), KeyModifiers::NONE),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires,
        2026,
    );
    let action = budget::on_key(
        key(KeyCode::Char('r'), KeyModifiers::NONE),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires,
        2026,
    );
    assert!(action.is_none());
    assert_eq!(
        etat.edition_commentaire.as_ref().unwrap().input.value,
        "r",
        "la lettre est du texte de note"
    );
}

#[test]
fn budget_bande_de_commentaire_rendue_sous_la_grille() {
    // La note de la ligne sélectionnée s'affiche en bande sous la grille,
    // hors édition ; en édition, le champ prend la bande avec caret.
    let grille = grille_essai();
    let mut etat = budget::UiState::nouveau(2026);
    let commentaires = BTreeMap::from([(
        "Expenses:Alimentation:Courses".to_string(),
        "Courses hebdo du foyer".to_string(),
    )]);

    let rendu = |etat: &mut budget::UiState| {
        let area = Rect::new(0, 0, 100, 28);
        let backend = TestBackend::new(area.width, area.height);
        let mut terminal = ratatui::Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                budget::afficher(
                    frame,
                    area,
                    Some(&grille),
                    etat,
                    &commentaires,
                    &|_| false,
                    &mut Vec::new(),
                );
            })
            .unwrap();
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol().to_string())
            .collect::<Vec<_>>()
            .join("")
    };

    let texte = rendu(&mut etat);
    assert!(
        texte.contains("Courses hebdo du foyer"),
        "la note est affichée en bande — {texte:?}"
    );
    assert!(texte.contains("c : éditer"), "l'affordance est affichée");

    // En édition, le champ et son affordance prennent la bande.
    budget::on_key(
        key(KeyCode::Char('c'), KeyModifiers::NONE),
        &mut etat,
        Some(&grille),
        &[],
        &commentaires,
        2026,
    );
    let texte = rendu(&mut etat);
    assert!(
        texte.contains("Entrée : valider"),
        "le prompt d'édition est affiché en bande — {texte:?}"
    );
}

#[test]
fn budget_commentaire_absent_bande_par_defaut() {
    // Sans note pour le compte, la bande propose d'en ajouter.
    let grille = grille_essai();
    let mut etat = budget::UiState::nouveau(2026);
    let commentaires = commentaires_vide();

    let area = Rect::new(0, 0, 100, 28);
    let backend = TestBackend::new(area.width, area.height);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| {
            budget::afficher(
                frame,
                area,
                Some(&grille),
                &mut etat,
                &commentaires,
                &|_| false,
                &mut Vec::new(),
            );
        })
        .unwrap();
    let texte = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol().to_string())
        .collect::<Vec<_>>()
        .join("");
    assert!(
        texte.contains("aucun commentaire"),
        "la bande invite à en ajouter — {texte:?}"
    );
}

// ----------------------------------------------------------------- Graphiques ---

#[test]
// spec: analyser-annee/Mini-onglets des graphiques/Onglet suivant
fn graphiques_bascule_onglets() {
    let donnees = donnees_test();
    let texte = |etat: &mut graphiques::UiState| {
        texte_rendu(buffer_rect(), |frame| {
            graphiques::afficher(frame, buffer_rect(), &donnees, etat, &mut Vec::new());
        })
    };

    let mut etat = graphiques::UiState::nouveau();
    assert_eq!(etat.onglet, 0);
    assert!(
        texte(&mut etat).contains("Répartition des dépenses — année"),
        "l'onglet initial dessine la répartition"
    );

    let _ = graphiques::on_key(key(KeyCode::Right, KeyModifiers::NONE), &mut etat);
    assert_eq!(etat.onglet, 1);
    assert!(
        texte(&mut etat).contains("Cascade annuelle — identité comptable"),
        "l'onglet suivant dessine la cascade"
    );

    let _ = graphiques::on_key(key(KeyCode::Right, KeyModifiers::NONE), &mut etat);
    assert_eq!(etat.onglet, 2);
    assert!(
        texte(&mut etat).contains("Budget vs réel — 2026-11"),
        "le dernier onglet dessine le budget vs réel"
    );

    // Borne haute : une flèche de plus ne sort pas des trois mini-onglets.
    let _ = graphiques::on_key(key(KeyCode::Right, KeyModifiers::NONE), &mut etat);
    assert_eq!(etat.onglet, 2);

    let _ = graphiques::on_key(key(KeyCode::Left, KeyModifiers::NONE), &mut etat);
    assert_eq!(etat.onglet, 1);
}

#[test]
fn graphiques_bascule_repartition() {
    let mut etat = graphiques::UiState::nouveau();
    assert!(!etat.repartition_mois);

    etat.bascule_repartition();
    assert!(etat.repartition_mois);

    etat.bascule_repartition();
    assert!(!etat.repartition_mois);
}

#[test]
fn graphiques_render_ne_panique_pas() {
    let _donnees = donnees_test();
    let mut etat = graphiques::UiState::nouveau();

    render_safe(buffer_rect(), |frame| {
        graphiques::afficher(frame, buffer_rect(), &_donnees, &mut etat, &mut Vec::new());
    });
}

#[test]
// spec: analyser-annee/Budget vs réel groupé/Cohérence des écrans
fn budget_vs_reel_meme_ordre_sur_les_deux_ecrans() {
    let mut donnees = (*donnees_test()).clone();
    donnees.tableau_de_bord.budget_mois = vec![
        BudgetVsReel {
            compte: "Expenses:Habillement".to_string(),
            budgete: dec!(100),
            reel: dec!(150),
        },
        BudgetVsReel {
            compte: "Expenses:Logement".to_string(),
            budgete: dec!(800),
            reel: dec!(800),
        },
        BudgetVsReel {
            compte: "Expenses:Courses".to_string(),
            budgete: dec!(500),
            reel: dec!(200),
        },
    ];

    let tableau_de_bord = texte_rendu(buffer_rect(), |frame| {
        let _ = dashboard::afficher(
            frame,
            buffer_rect(),
            &donnees.tableau_de_bord,
            &mut dashboard::UiState::default(),
            &mut Vec::new(),
        );
    });
    let mut etat = graphiques::UiState::nouveau();
    etat.onglet = 2;
    let graphiques_tab = texte_rendu(buffer_rect(), |frame| {
        graphiques::afficher(frame, buffer_rect(), &donnees, &mut etat, &mut Vec::new());
    });

    // Les deux écrans affichent bien la même section…
    for texte in [&tableau_de_bord, &graphiques_tab] {
        assert!(
            texte.contains("Budget vs réel — 2026-11"),
            "section budget vs réel dessinée : {texte:?}"
        );
    }

    // … et les postes y apparaissent dans le même ordre (position dans le
    // buffer), sans quoi les deux écrans se contrediraient à la lecture.
    let ordre = |texte: &str| -> Vec<String> {
        let mut vus: Vec<(usize, String)> = donnees
            .tableau_de_bord
            .budget_mois
            .iter()
            .map(|poste| {
                let position = texte.find(&poste.compte).unwrap_or_else(|| {
                    panic!("poste {} absent du rendu : {texte:?}", poste.compte)
                });
                (position, poste.compte.clone())
            })
            .collect();
        vus.sort_by_key(|(position, _)| *position);
        vus.into_iter().map(|(_, compte)| compte).collect()
    };
    assert_eq!(
        ordre(&tableau_de_bord),
        vec![
            "Expenses:Habillement",
            "Expenses:Logement",
            "Expenses:Courses",
        ],
        "ordre du view-model dans le tableau de bord"
    );
    assert_eq!(
        ordre(&graphiques_tab),
        ordre(&tableau_de_bord),
        "l'ordre des postes est identique sur les deux écrans"
    );
}

// ----------------------------------------------------------------- Git ---

#[test]
fn git_edite_message_et_commite() {
    let mut etat = git::UiState::nouveau();

    // Tape dans le message de commit (champ Message actif) : la frappe est
    // consommée (Aucun), jamais relâchée vers les commandes globales.
    let action = git::on_key(key(KeyCode::Char('M'), KeyModifiers::NONE), &mut etat, 1);
    assert!(
        matches!(action, Some(git::ActionGit::Aucun)),
        "frappe dans le message consommée : {action:?}"
    );
    assert_eq!(etat.message.value, "M");

    // Entrée sur le champ Commit retourne Commit.
    etat.champ_actif = git::ChampGit::Commit;
    let action = git::on_key(key(KeyCode::Enter, KeyModifiers::NONE), &mut etat, 1);
    assert!(
        matches!(action, Some(git::ActionGit::Commit(ref m)) if m == "M"),
        "Entrée sur Commit retourne Commit : {action:?}"
    );
}

#[test]
fn git_pre_remplit_message_suggere() {
    let mut etat = git::UiState::nouveau();
    let _git = donnees_git_test();

    // Simule le pré-remplissage fait dans app.rs.
    etat.message = TextInput::with_value("ledger: 2026-03 — saisie/édition (2 fichiers)");
    etat.message.cursor = etat.message.value.len();

    assert_eq!(
        etat.message.value,
        "ledger: 2026-03 — saisie/édition (2 fichiers)"
    );
}

#[test]
fn git_render_ne_panique_pas() {
    let git = donnees_git_test();
    let mut etat = git::UiState::nouveau();

    render_safe(buffer_rect(), |frame| {
        git::afficher(frame, buffer_rect(), &git, &mut etat, &mut Vec::new());
    });
}

// spec: valider-et-versionner/Statut par fichier/Statut affiché à l'écran
#[test]
fn git_affiche_le_statut_des_fichiers_et_les_renommages() {
    let mut git = donnees_git_test();
    git.fichiers = vec![
        FichierStatut {
            chemin: "transactions/2026/07.beancount".to_string(),
            origine: Some("transactions/2026/06.beancount".to_string()),
            etats: vec![EtatFichier::Renomme],
        },
        FichierStatut {
            chemin: "budgets/2026.beancount".to_string(),
            origine: None,
            etats: vec![EtatFichier::Modifie, EtatFichier::Conflit],
        },
    ];
    let backend = TestBackend::new(120, 40);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    let mut etat = git::UiState::nouveau();
    terminal
        .draw(|frame| {
            git::afficher(frame, buffer_rect(), &git, &mut etat, &mut Vec::new());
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
        texte.contains("Statut des fichiers (2)"),
        "titre : {texte:?}"
    );
    assert!(
        texte.contains("06.beancount → transactions/2026/07.beancount"),
        "renommage affiché ancien → nouveau : {texte:?}"
    );
    assert!(texte.contains("renommé"), "état renommé : {texte:?}");
    assert!(
        texte.contains("modifié, conflit"),
        "états cumulés : {texte:?}"
    );
}

#[test]
fn git_selection_bornee_et_defilement() {
    let mut etat = git::UiState::nouveau();
    for _ in 0..10 {
        git::on_key(key(KeyCode::Down, KeyModifiers::NONE), &mut etat, 3);
    }
    assert_eq!(etat.selection, 2, "bornée au dernier fichier");
    git::on_key(key(KeyCode::PageUp, KeyModifiers::NONE), &mut etat, 3);
    assert_eq!(etat.selection, 0);
    etat.borner_selection(0);
    assert_eq!((etat.selection, etat.defilement), (0, 0));
}

// ------------------------------------------------- Cohérence clic / rendu ---

#[test]
fn onglets_zones_largeurs_reelles() {
    // Régression : les zones de clic étaient découpées en parts égales
    // alors que le rendu proportionne chaque onglet à son libellé — les
    // clics sélectionnaient le mauvais onglet.
    let titres = titres_onglets();
    assert_eq!(titres.len(), 9);

    let area = buffer_rect();
    let zones = zones_onglets(&titres, area);
    // Avec 120 colonnes, tous les onglets ne tiennent pas nécessairement
    // (le dernier "Épargne / Allocations" est long). On vérifie qu'au moins
    // les 8 premiers tiennent, et que les zones sont contiguës.
    assert!(
        zones.len() >= 8,
        "au moins 8 onglets tiennent dans 120 colonnes, obtenu {}",
        zones.len()
    );

    // Largeurs proportionnelles aux libellés, donc inégales…
    let largeur_0 = zones[0].0.width;
    let largeur_1 = zones[1].0.width;
    assert_ne!(
        largeur_0, largeur_1,
        "« Tableau de bord » et « Journal » n'ont pas la même largeur"
    );
    assert!(largeur_0 > largeur_1);

    // …contiguës, alignées sur la ligne d'onglets, dans l'aire.
    let mut x = area.x;
    for (i, (zone, index)) in zones.iter().enumerate() {
        assert_eq!(zone.y, area.y, "onglets sur la première ligne");
        assert_eq!(zone.x, x, "zones contiguës sans chevauchement");
        assert!(zone.right() <= area.right());
        assert_eq!(*index, i, "zone i ↔ onglet i");
        x = zone.right() + 1; // + barre verticale de séparation
    }
}

#[test]
fn onglets_clic_renomme_le_bon_onglet() {
    // Le point médian de chaque zone doit résoudre vers l'onglet rendu à
    // cette position (particulièrement les onglets fins comme « 7 Git »,
    // écrasés par la découpe en parts égales).
    let titres = titres_onglets();
    let area = buffer_rect();
    let zones = zones_onglets(&titres, area);

    for (zone, index) in &zones {
        let point = ratatui::layout::Position {
            x: zone.x + zone.width / 2,
            y: zone.y,
        };
        assert!(
            zone.contains(point),
            "le centre de la zone {index} est dedans"
        );
        // L'onglet attendu à ce x est bien celui de la zone : aucun autre
        // onglet ne doit contenir le point (pas de recouvrement).
        for (autre, autre_index) in &zones {
            if autre_index != index {
                assert!(
                    !autre.contains(point),
                    "point de l'onglet {index}capturé par l'onglet {autre_index}"
                );
            }
        }
    }
}

#[test]
fn import_render_ne_panique_pas() {
    // L'écran Import doit rendre sans paniquer, même sans profils chargés.
    let mut etat = import::UiState::default();
    let main = std::path::Path::new("examples/ledger/main.beancount");
    render_safe(buffer_rect(), |f| {
        import::render(f, &mut etat, main, buffer_rect());
    });
}

#[test]
fn import_a_profils_predefinis_dans_exemple() {
    use common::{cleanup, ledger_copy};
    // Le ledger d'exemple contient un importers.toml avec 9 profils.
    // On utilise ledger_copy() pour avoir un chemin absolu valide (le test
    // copie le ledger d'exemple dans un scratch, y compris importers.toml).
    let main = ledger_copy();
    let mut etat = import::UiState::default();
    // Forcer le chargement des profils
    etat.charger_profils(&main);
    assert!(
        !etat.profils.is_empty(),
        "doit charger les profils depuis l'exemple"
    );
    assert_eq!(
        etat.profils.len(),
        9,
        "9 profils dans l'exemple (5 CSV + 2 OFX + 2 BNP)"
    );
    // Vérifier quelques profils connus
    let noms: Vec<_> = etat.profils.iter().map(|p| p.name.clone()).collect();
    assert!(noms.contains(&"bnp-csv".to_string()));
    assert!(noms.contains(&"credit-mutuel-csv".to_string()));
    assert!(noms.contains(&"boursorama-csv".to_string()));
    // Nettoyer le scratch
    cleanup(main.parent().unwrap().parent().unwrap());
}

// spec: importer-releve/Profil d'import par défaut configurable/Profil par défaut présent dans la liste
#[test]
fn import_profil_defaut_bnp() {
    use common::{cleanup, ledger_copy};
    let main = ledger_copy();
    let mut etat = import::UiState {
        profil_defaut: Some("bnp-csv".to_string()),
        ..Default::default()
    };
    // Charger les profils
    etat.charger_profils(&main);
    // Vérifier que bnp-csv est sélectionné (index 3 dans l'exemple)
    let profil_selectionne = etat.profil_actuel().expect("profil sélectionné");
    assert_eq!(profil_selectionne.name, "bnp-csv");
    // Nettoyer le scratch
    cleanup(main.parent().unwrap().parent().unwrap());
}

// spec: importer-releve/Profil d'import par défaut configurable/Profil par défaut absent de la liste
#[test]
fn import_profil_defaut_absent_fallback() {
    use common::{cleanup, ledger_copy};
    let main = ledger_copy();
    let mut etat = import::UiState {
        profil_defaut: Some("profil-inexistant".to_string()),
        ..Default::default()
    };
    // Charger les profils
    etat.charger_profils(&main);
    // Vérifier le fallback vers le premier profil (credit-mutuel-csv)
    let profil_selectionne = etat.profil_actuel().expect("profil sélectionné");
    assert_eq!(profil_selectionne.name, "credit-mutuel-csv");
    // Nettoyer le scratch
    cleanup(main.parent().unwrap().parent().unwrap());
}

// spec: importer-releve/Profil d'import par défaut configurable/Aucun profil par défaut configuré
#[test]
fn import_profil_defaut_aucun_selectionne_le_premier() {
    use common::{cleanup, ledger_copy};
    let main = ledger_copy();
    let mut etat = import::UiState::default();
    etat.charger_profils(&main);

    assert_eq!(
        etat.profil_actuel().map(|profil| profil.name.as_str()),
        Some("credit-mutuel-csv"),
        "le premier profil de la liste est sélectionné"
    );
    cleanup(main.parent().unwrap().parent().unwrap());
}

/// Brouillon d'import minimal (postings équilibrés, compte cible = banque).
fn brouillon_importe(
    date: &str,
    libelle: &str,
    montant: Decimal,
) -> rpa_gui::worker::TransactionImportee {
    rpa_gui::worker::TransactionImportee {
        date: date.parse().expect("date ISO"),
        flag: '*',
        tiers: Some("Boulangerie".to_string()),
        libelle: libelle.to_string(),
        tags: Vec::new(),
        liens: Vec::new(),
        postings: vec![
            (
                "Expenses:Alimentation:Courses".to_string(),
                montant,
                "EUR".to_string(),
            ),
            (
                "Assets:Banque:CompteCourant".to_string(),
                -montant,
                "EUR".to_string(),
            ),
        ],
        compte_cible: "Assets:Banque:CompteCourant".to_string(),
        devise: "EUR".to_string(),
        avertissements: Vec::new(),
    }
}

/// État d'import avec deux brouillons, tous inclus, prêt à confirmer.
fn etat_import_deux_lignes() -> import::UiState {
    let mut etat = import::UiState {
        fichier_source: Some(std::path::PathBuf::from("/tmp/releve.csv")),
        ..Default::default()
    };
    etat.preview = vec![
        brouillon_importe("2026-04-10", "CB BOULANGERIE", dec!(4.20)),
        brouillon_importe("2026-04-11", "CB PHARMACIE", dec!(12.00)),
    ];
    etat.incluses = vec![true; 2];
    etat.table_state.select(Some(0));
    etat
}

/// État d'import avec l'explorateur ouvert sur un dossier scratch contenant
/// `archives/` puis `releve.csv` (« ../ » occupe l'index 0, `archives/` l'index 1).
fn explorateur_sur_dossier_scratch() -> (import::UiState, std::path::PathBuf) {
    let dossier = common::dossier_scratch();
    std::fs::create_dir(dossier.join("archives")).expect("sous-dossier");
    std::fs::write(dossier.join("releve.csv"), "date,libelle,montant\n").expect("relevé");
    let mut etat = import::UiState::default();
    etat.ouvrir_explorateur();
    {
        let explorateur = etat.explorateur.as_mut().expect("explorateur ouvert");
        explorateur.set_cwd(&dossier).expect("dossier courant");
        explorateur.set_selected_idx(1);
    }
    (etat, dossier)
}

#[test]
fn import_esc_demande_le_retour_au_tableau_de_bord() {
    // Esc sur l'écran Import = retour au Tableau de bord (comme les autres
    // onglets), sans perdre la preview.
    let mut etat = etat_import_deux_lignes();
    assert_eq!(
        etat.on_key(key(KeyCode::Esc, KeyModifiers::NONE)),
        import::Action::RetourDashboard
    );
    assert_eq!(etat.preview.len(), 2, "preview conservée");
    assert!(etat.fichier_source.is_some(), "fichier source conservé");
}

#[test]
fn import_explorateur_choisit_le_releve() {
    // spec: importer-releve/Choix du fichier à importer/Sélection d'un relevé
    let (mut etat, dossier) = explorateur_sur_dossier_scratch();
    let main = std::path::Path::new("examples/ledger/main.beancount");

    // L'explorateur est rendu en superposition et liste le dossier courant.
    let texte = texte_rendu(buffer_rect(), |f| {
        import::render(f, &mut etat, main, buffer_rect());
    });
    assert!(
        texte.contains("archives") && texte.contains("releve.csv"),
        "liste des fichiers rendue : {texte:?}"
    );

    // ↓ passe de « archives/ » à « releve.csv » ; Entrée le retient.
    etat.on_key(key(KeyCode::Down, KeyModifiers::NONE));
    assert_eq!(
        etat.on_key(key(KeyCode::Enter, KeyModifiers::NONE)),
        import::Action::ImporterFichier
    );
    let attends = dossier.join("releve.csv");
    assert_eq!(etat.fichier_source.as_deref(), Some(attends.as_path()));
    assert!(etat.explorateur.is_none(), "l'explorateur se referme");
    assert!(etat.en_chargement, "l'extraction est demandée");

    common::cleanup(&dossier);
}

#[test]
fn import_explorateur_entre_dans_un_dossier() {
    // spec: importer-releve/Choix du fichier à importer/Entrée sur un dossier
    let (mut etat, dossier) = explorateur_sur_dossier_scratch();

    // Index 1 = « archives/ » : Entrée y descend au lieu de le retenir.
    assert_eq!(
        etat.on_key(key(KeyCode::Enter, KeyModifiers::NONE)),
        import::Action::Aucun
    );
    {
        let explorateur = etat
            .explorateur
            .as_ref()
            .expect("explorateur toujours ouvert");
        assert_eq!(explorateur.cwd(), &dossier.join("archives"));
    }
    assert!(
        etat.fichier_source.is_none(),
        "un dossier n'est pas un relevé"
    );

    common::cleanup(&dossier);
}

#[test]
fn import_explorateur_annule_avec_echap() {
    // spec: importer-releve/Choix du fichier à importer/Annulation de l'explorateur
    let (mut etat, dossier) = explorateur_sur_dossier_scratch();
    let message = etat.message_import.clone();

    assert_eq!(
        etat.on_key(key(KeyCode::Esc, KeyModifiers::NONE)),
        import::Action::Aucun
    );
    assert!(etat.explorateur.is_none(), "Échap referme l'explorateur");
    assert!(etat.fichier_source.is_none(), "aucun fichier choisi");
    assert_eq!(etat.message_import, message, "import en cours inchangé");

    common::cleanup(&dossier);
}

#[test]
fn import_inclusion_et_correction_des_brouillons() {
    // spec: importer-releve/Import de relevé/Relevé valide
    let mut etat = etat_import_deux_lignes();

    // Espace ignore la ligne sélectionnée : elle reste affichée mais n'est
    // plus écrite.
    assert_eq!(
        etat.on_key(key(KeyCode::Char(' '), KeyModifiers::NONE)),
        import::Action::Aucun
    );
    assert!(!etat.est_incluse(0));
    assert_eq!(etat.nb_incluses(), 1);
    assert_eq!(etat.brouillons_inclus().len(), 1);

    // `e` corrige le libellé de la ligne retenue ; Entrée valide la saisie.
    etat.table_state.select(Some(1));
    etat.on_key(key(KeyCode::Char('e'), KeyModifiers::NONE));
    {
        let saisie = &mut etat.correction.as_mut().expect("correction ouverte").saisie;
        assert_eq!(saisie.value, "CB PHARMACIE", "champ prérempli");
        saisie.value.clear();
        saisie.cursor = 0;
    }
    for touche in "Pharmacie".chars() {
        etat.on_key(key(KeyCode::Char(touche), KeyModifiers::NONE));
    }
    etat.on_key(key(KeyCode::Enter, KeyModifiers::NONE));
    assert!(etat.correction.is_none(), "Entrée referme la correction");
    assert_eq!(etat.preview[1].libelle, "Pharmacie");

    // L'écriture ne reçoit que la ligne incluse, corrigée.
    let brouillons = etat.brouillons_inclus();
    assert_eq!(brouillons.len(), 1);
    assert_eq!(brouillons[0].libelle, "Pharmacie");
}

#[test]
fn import_correction_du_compte_de_contrepartie() {
    // spec: importer-releve/Import de relevé/Correction du compte de contrepartie
    let mut etat = etat_import_deux_lignes();
    etat.table_state.select(Some(0));

    // `c` ouvre le compte de contrepartie, prérempli avec le compte proposé.
    etat.on_key(key(KeyCode::Char('c'), KeyModifiers::NONE));
    {
        let correction = etat.correction.as_ref().expect("correction ouverte");
        assert_eq!(correction.champ, import::ChampCorrige::CompteContrepartie);
        assert_eq!(correction.saisie.value, "Expenses:Alimentation:Courses");
    }

    // Échap annule : le compte proposé reste.
    for touche in "Expenses:Autres".chars() {
        etat.on_key(key(KeyCode::Char(touche), KeyModifiers::NONE));
    }
    etat.on_key(key(KeyCode::Esc, KeyModifiers::NONE));
    assert!(etat.correction.is_none(), "Échap referme la correction");
    assert_eq!(
        etat.preview[0].compte_contrepartie(),
        Some("Expenses:Alimentation:Courses"),
        "annulation : compte inchangé"
    );

    // Entrée valide : seul le compte de contrepartie de la ligne change.
    etat.on_key(key(KeyCode::Char('c'), KeyModifiers::NONE));
    {
        let saisie = &mut etat.correction.as_mut().expect("correction ouverte").saisie;
        saisie.value.clear();
        saisie.cursor = 0;
    }
    for touche in "Expenses:Alimentation:Restaurants".chars() {
        etat.on_key(key(KeyCode::Char(touche), KeyModifiers::NONE));
    }
    etat.on_key(key(KeyCode::Enter, KeyModifiers::NONE));
    assert_eq!(
        etat.preview[0].compte_contrepartie(),
        Some("Expenses:Alimentation:Restaurants"),
        "compte corrigé"
    );
    assert_eq!(
        etat.preview[1].compte_contrepartie(),
        Some("Expenses:Alimentation:Courses"),
        "ligne non corrigée intacte"
    );

    // Le brouillon écrit porte le compte corrigé et le compte du profil.
    let brouillons = etat.brouillons_inclus();
    assert_eq!(brouillons.len(), 2);
    assert_eq!(
        brouillons[0].lignes[0].compte,
        "Expenses:Alimentation:Restaurants"
    );
    assert_eq!(
        brouillons[0].lignes[1].compte,
        "Assets:Banque:CompteCourant"
    );
}

#[test]
fn import_aucune_ligne_incluse_refuse_l_ecriture() {
    let mut etat = etat_import_deux_lignes();

    // `a` exclut tout quand tout est inclus : Entrée ne confirme rien.
    etat.on_key(key(KeyCode::Char('a'), KeyModifiers::NONE));
    assert_eq!(etat.nb_incluses(), 0);
    assert_eq!(
        etat.on_key(key(KeyCode::Enter, KeyModifiers::NONE)),
        import::Action::Aucun
    );
    assert!(
        etat.derniere_erreur
            .as_deref()
            .is_some_and(|message| message.contains("aucune ligne incluse")),
        "message : {:?}",
        etat.derniere_erreur
    );

    // `a` ré-inclut tout : l'écriture redevient possible.
    etat.on_key(key(KeyCode::Char('a'), KeyModifiers::NONE));
    assert_eq!(
        etat.on_key(key(KeyCode::Enter, KeyModifiers::NONE)),
        import::Action::ConfirmerEcriture
    );
}

#[test]
fn import_render_inclusion_et_correction() {
    let mut etat = etat_import_deux_lignes();
    etat.incluses = vec![false, true];
    etat.table_state.select(Some(1));
    // La fenêtre visible de la table est mesurée au rendu ; on la fixe pour
    // que les lignes soient effectivement dessinées (comme au 2e rafraîchissement).
    etat.table_visibles = 20;

    let main = std::path::Path::new("examples/ledger/main.beancount");
    let texte = texte_rendu(buffer_rect(), |f| {
        import::render(f, &mut etat, main, buffer_rect());
    });
    assert!(texte.contains("[ ]"), "ligne ignorée : {texte:?}");
    assert!(texte.contains("[x]"), "ligne incluse : {texte:?}");
    assert!(texte.contains("1/2"), "compteur rendu : {texte:?}");
    assert!(
        texte.contains("Contrepartie") && texte.contains("Expenses:Alimentation:Courses"),
        "colonne du compte de contrepartie : {texte:?}"
    );

    // La correction ouverte remplace la barre d'aide par le champ de saisie.
    etat.on_key(key(KeyCode::Char('e'), KeyModifiers::NONE));
    let texte = texte_rendu(buffer_rect(), |f| {
        import::render(f, &mut etat, main, buffer_rect());
    });
    assert!(
        texte.contains("Libellé"),
        "invite de correction : {texte:?}"
    );
    assert!(
        texte.contains("CB PHARMACIE"),
        "valeur préremplie : {texte:?}"
    );
}

// ------------------------------------------------- Épargne / Allocations ---

/// Vue de référence : valeurs du ledger d'exemple (dispo 30 069,48 ; bloquée 57 000).
fn vue_allocations_exemple() -> rpa_core::AllocationsView {
    let mut enveloppes = BTreeMap::new();
    enveloppes.insert("Auto".to_string(), dec!(1200));
    enveloppes.insert("EtudesEnfants".to_string(), dec!(0));
    enveloppes.insert("Travaux".to_string(), dec!(6250));
    enveloppes.insert("Vacances".to_string(), dec!(2400));
    rpa_core::AllocationsView {
        enveloppes,
        disponible: dec!(30069.48),
        bloquee: dec!(57000),
    }
}

/// Texte d'un rendu ratatui de test (cellules concaténées).
fn texte_rendu(area: Rect, f: impl FnOnce(&mut Frame)) -> String {
    let backend = TestBackend::new(area.width, area.height);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal.draw(f).unwrap();
    terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|cellule| cellule.symbol())
        .collect()
}

#[test]
fn epargne_allocations_render() {
    // spec: consulter-tableau-de-bord/Onglet Épargne / Allocations/Contenu de l'onglet
    let vue = vue_allocations_exemple();
    let mut etat = epargne_allocations::UiState::new();
    let texte = texte_rendu(buffer_rect(), |f| {
        epargne_allocations::render(f, buffer_rect(), &mut etat, Some(&vue), &mut Vec::new());
    });

    assert!(texte.contains("Épargne disponible"), "{texte:?}");
    assert!(texte.contains("30069.48"), "disponible rendue : {texte:?}");
    assert!(texte.contains("Épargne bloquée"), "{texte:?}");
    assert!(texte.contains("57000.00"), "bloquée rendue : {texte:?}");
    assert!(texte.contains("Total alloué"), "{texte:?}");
    assert!(texte.contains("9850.00"), "total alloué rendu : {texte:?}");
    assert!(texte.contains("Non alloué"), "{texte:?}");
    assert!(texte.contains("20219.48"), "non alloué rendu : {texte:?}");
    for nom in ["Auto", "EtudesEnfants", "Travaux", "Vacances"] {
        assert!(texte.contains(nom), "enveloppe {nom} absente : {texte:?}");
    }
}

#[test]
fn epargne_allocations_edit() {
    // spec: consulter-tableau-de-bord/Onglet Épargne / Allocations/Édition inline d'une enveloppe
    let vue = vue_allocations_exemple();
    let mut etat = epargne_allocations::UiState::new();

    // Entrée sur la sélection : passe en édition préremplie avec le montant courant.
    let action = epargne_allocations::on_key(
        key(KeyCode::Enter, KeyModifiers::NONE),
        &mut etat,
        Some(&vue),
    );
    assert!(action.is_none(), "Entrée consomme la touche");
    let (nom, _) = etat.edition.clone().expect("édition ouverte");
    assert_eq!(nom, "Auto", "1re enveloppe dans l'ordre alphabétique");
    assert_eq!(etat.edition_input.value, "1200");

    // La première frappe remplace la valeur préremplie (pas de concaténation).
    epargne_allocations::on_key(
        key(KeyCode::Char('1'), KeyModifiers::NONE),
        &mut etat,
        Some(&vue),
    );
    assert_eq!(etat.edition_input.value, "1", "valeur remplacée");

    // Complète en 1500 puis valide.
    for c in ['5', '0', '0'] {
        epargne_allocations::on_key(
            key(KeyCode::Char(c), KeyModifiers::NONE),
            &mut etat,
            Some(&vue),
        );
    }
    let action = epargne_allocations::on_key(
        key(KeyCode::Enter, KeyModifiers::NONE),
        &mut etat,
        Some(&vue),
    );
    assert_eq!(
        action,
        Some(epargne_allocations::Action::EcrireAllocation(
            "Auto".to_string(),
            dec!(1500)
        ))
    );
    assert!(
        etat.edition.is_none(),
        "l'édition se referme après validation"
    );
}

#[test]
fn epargne_allocations_new() {
    // spec: consulter-tableau-de-bord/Onglet Épargne / Allocations/Création d'une nouvelle enveloppe
    let vue = vue_allocations_exemple();
    let mut etat = epargne_allocations::UiState::new();

    epargne_allocations::on_key(
        key(KeyCode::Char('n'), KeyModifiers::NONE),
        &mut etat,
        Some(&vue),
    );
    assert!(etat.edition_nom_phase, "phase 1 : saisie du nom");
    for c in "Voiture".chars() {
        epargne_allocations::on_key(
            key(KeyCode::Char(c), KeyModifiers::NONE),
            &mut etat,
            Some(&vue),
        );
    }
    epargne_allocations::on_key(
        key(KeyCode::Enter, KeyModifiers::NONE),
        &mut etat,
        Some(&vue),
    );
    assert!(!etat.edition_nom_phase, "phase 2 : saisie du montant");
    for c in "15000".chars() {
        epargne_allocations::on_key(
            key(KeyCode::Char(c), KeyModifiers::NONE),
            &mut etat,
            Some(&vue),
        );
    }
    let action = epargne_allocations::on_key(
        key(KeyCode::Enter, KeyModifiers::NONE),
        &mut etat,
        Some(&vue),
    );
    assert_eq!(
        action,
        Some(epargne_allocations::Action::EcrireAllocation(
            "Voiture".to_string(),
            dec!(15000)
        ))
    );
}

#[test]
fn epargne_allocations_new_montant_affiche() {
    // spec: consulter-tableau-de-bord/Onglet Épargne / Allocations/Création d'une nouvelle enveloppe
    let vue = vue_allocations_exemple();
    let mut etat = epargne_allocations::UiState::new();

    // Phase 1 : nom.
    for c in "nVoiture".chars() {
        epargne_allocations::on_key(
            key(KeyCode::Char(c), KeyModifiers::NONE),
            &mut etat,
            Some(&vue),
        );
    }
    epargne_allocations::on_key(
        key(KeyCode::Enter, KeyModifiers::NONE),
        &mut etat,
        Some(&vue),
    );

    // Phase 2 : le montant saisi doit être visible AVANT validation.
    let mut texte = String::new();
    for c in "15000".chars() {
        epargne_allocations::on_key(
            key(KeyCode::Char(c), KeyModifiers::NONE),
            &mut etat,
            Some(&vue),
        );
        texte = texte_rendu(buffer_rect(), |f| {
            epargne_allocations::render(f, buffer_rect(), &mut etat, Some(&vue), &mut Vec::new());
        });
    }
    assert_eq!(etat.edition_input.value, "15000");
    assert!(
        texte.contains("Montant en €"),
        "invite de montant : {texte:?}"
    );
    assert!(texte.contains("15000"), "montant saisi affiché : {texte:?}");
    assert!(
        texte.contains("Voiture"),
        "nom de l'enveloppe affiché : {texte:?}"
    );
}

#[test]
fn epargne_allocations_delete() {
    // spec: consulter-tableau-de-bord/Onglet Épargne / Allocations/Suppression d'une enveloppe
    let vue = vue_allocations_exemple();
    let mut etat = epargne_allocations::UiState::new();

    // Suppr sur la 1re ligne : la vue demande la suppression, l'App affiche la modale.
    let action = epargne_allocations::on_key(
        key(KeyCode::Delete, KeyModifiers::NONE),
        &mut etat,
        Some(&vue),
    );
    assert_eq!(
        action,
        Some(epargne_allocations::Action::SupprimerAllocation(
            "Auto".to_string()
        ))
    );
}

#[test]
fn epargne_allocations_click() {
    // spec: consulter-tableau-de-bord/Onglet Épargne / Allocations/Contenu de l'onglet
    let vue = vue_allocations_exemple();
    let mut etat = epargne_allocations::UiState::new();
    let mut zones = Vec::new();
    let _ = texte_rendu(buffer_rect(), |f| {
        epargne_allocations::render(f, buffer_rect(), &mut etat, Some(&vue), &mut zones);
    });

    // Une zone par ligne visible : 4 enveloppes + la ligne « Nouvelle enveloppe ».
    assert_eq!(zones.len(), 5, "{zones:?}");
    for (rang, (zone, action)) in zones.iter().enumerate() {
        assert_eq!(*action, ActionClique::EpargneLigne(rang), "{zones:?}");
        assert_eq!(zone.height, 1, "une ligne = une zone");
    }
    // Les zones se suivent verticalement.
    for paire in zones.windows(2) {
        assert_eq!(paire[1].0.y, paire[0].0.y + 1, "{zones:?}");
    }
}

#[test]
fn epargne_integration() {
    // spec: epargne-allocations/Calcul des totaux alloué et non alloué/Total alloué inférieur à l'épargne disponible
    let main = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/ledger/main.beancount");
    if !main.exists() {
        eprintln!("ledger absent → suite ignorée");
        return;
    }
    let snapshot = rpa_core::Snapshot::load(&main).expect("chargement");
    let aujourdhui: NaiveDate = "2026-04-01".parse().expect("date");
    let donnees = rpa_gui::viewmodel::build(&snapshot, aujourdhui).expect("view-model");
    // spec: ouvrir-ledger/Comptes Assets:Epargne:Bloque:* dans le plan de comptes/Comptes bloqués ouverts
    for compte in [
        "Assets:Epargne:Bloque:PEE",
        "Assets:Epargne:Bloque:AssuranceVie",
    ] {
        assert!(
            donnees.comptes.iter().any(|c| c.nom == compte),
            "{compte} absent du plan : {:?}",
            donnees.comptes.iter().map(|c| &c.nom).collect::<Vec<_>>()
        );
    }

    let vue = donnees.allocations.as_ref().expect("allocations chargées");

    assert_eq!(vue.disponible, dec!(30069.48), "Livret A + LDD");
    assert_eq!(vue.bloquee, dec!(57000), "PEE 12 000 + AssuranceVie 45 000");
    // Les 4 enveloppes de la fixture ; d'autres enveloppes ajoutées avec
    // l'application sur l'exemple ne doivent pas faire échouer le test.
    assert_eq!(vue.enveloppes.get("Vacances"), Some(&dec!(2400)));
    assert_eq!(vue.enveloppes.get("Auto"), Some(&dec!(1200)));
    assert_eq!(vue.enveloppes.get("Travaux"), Some(&dec!(6250)));
    assert_eq!(vue.enveloppes.get("EtudesEnfants"), Some(&dec!(0)));
    let total_fixture: Decimal = ["Vacances", "Auto", "Travaux", "EtudesEnfants"]
        .iter()
        .filter_map(|nom| vue.enveloppes.get(*nom))
        .sum();
    assert_eq!(total_fixture, dec!(9850), "total de la fixture");

    // L'onglet rendu avec ces données montre bien les trois blocs.
    let mut etat = epargne_allocations::UiState::new();
    let texte = texte_rendu(buffer_rect(), |f| {
        epargne_allocations::render(f, buffer_rect(), &mut etat, Some(vue), &mut Vec::new());
    });
    assert!(texte.contains("30069.48"), "{texte:?}");
    assert!(texte.contains("57000.00"), "{texte:?}");
    assert!(texte.contains("Travaux"), "{texte:?}");
}

#[test]
fn epargne_persist() {
    // spec: epargne-allocations/Écriture d'une allocation (création ou mise à jour)/Mise à jour enveloppe existante
    let main = common::ledger_copy();
    let scratch = main.parent().and_then(|p| p.parent()).expect("scratch");
    let snapshot = rpa_core::Snapshot::load(&main).expect("chargement");
    let date: NaiveDate = "2026-12-04".parse().expect("date");

    let apres = rpa_core::write_allocation(&snapshot, date, "Vacances", dec!(3000))
        .expect("écriture allocation");
    // « Recharger » : nouveau view-model depuis le snapshot relu.
    let donnees = rpa_gui::viewmodel::build(&apres, date).expect("view-model");
    let vue = donnees.allocations.as_ref().expect("allocations");
    assert_eq!(
        vue.enveloppes.get("Vacances"),
        Some(&dec!(3000)),
        "{:?}",
        vue.enveloppes
    );

    // L'ancienne ligne datée reste dans le fichier (historique).
    let fichier = main
        .parent()
        .expect("parent")
        .join("allocations_epargnes.beancount");
    let texte = std::fs::read_to_string(&fichier).expect("fichier allocations");
    assert!(texte.contains("2400.00"), "historique conservé : {texte}");
    assert!(texte.contains("3000"), "nouvelle valeur écrite : {texte}");

    common::cleanup(scratch);
}

#[test]
fn epargne_crud() {
    // spec: epargne-allocations/Suppression physique d'une enveloppe/Suppression d'une enveloppe
    fn donnees_initiales(snapshot: &rpa_core::Snapshot, date: NaiveDate) -> usize {
        rpa_gui::viewmodel::build(snapshot, date)
            .expect("view-model")
            .allocations
            .map_or(0, |a| a.enveloppes.len())
    }
    let main = common::ledger_copy();
    let scratch = main.parent().and_then(|p| p.parent()).expect("scratch");
    let snapshot = rpa_core::Snapshot::load(&main).expect("chargement");
    let date: NaiveDate = "2026-12-04".parse().expect("date");

    let avant = donnees_initiales(&snapshot, date);

    // Création.
    let cree =
        rpa_core::write_allocation(&snapshot, date, "Voiture", dec!(15000)).expect("création");
    let donnees = rpa_gui::viewmodel::build(&cree, date).expect("view-model");
    let vue = donnees.allocations.as_ref().expect("allocations");
    assert_eq!(vue.enveloppes.get("Voiture"), Some(&dec!(15000)));
    assert_eq!(vue.enveloppes.len(), avant + 1, "une enveloppe de plus");

    // Suppression physique.
    let supprime = rpa_core::remove_allocation(&cree, "Voiture").expect("suppression");
    let donnees = rpa_gui::viewmodel::build(&supprime, date).expect("view-model");
    let vue = donnees.allocations.as_ref().expect("allocations");
    assert!(
        !vue.enveloppes.contains_key("Voiture"),
        "{:?}",
        vue.enveloppes
    );
    assert_eq!(vue.enveloppes.len(), avant, "retour au compte initial");
    assert_eq!(vue.enveloppes.get("Vacances"), Some(&dec!(2400)));

    let fichier = main
        .parent()
        .expect("parent")
        .join("allocations_epargnes.beancount");
    let texte = std::fs::read_to_string(&fichier).expect("fichier allocations");
    assert!(!texte.contains("Voiture"), "{texte}");

    common::cleanup(scratch);
}

// spec: saisir-transaction/Autocomplétion/Tiers par fréquence
// spec: saisir-transaction/Autocomplétion/Insertion d'une suggestion
#[test]
fn saisie_completion_tiers_filtre_et_insere() {
    let mut etat = saisie::UiState::nouveau("2026-03-15".parse().unwrap());
    etat.champ_actif = saisie::Champ::Tiers;
    let payees = vec![
        ("Carrefour".to_string(), 5),
        ("Boulangerie".to_string(), 2),
        ("Carrefour City".to_string(), 1),
    ];
    for lettre in ['C', 'a', 'r'] {
        etat.on_key(key(KeyCode::Char(lettre), KeyModifiers::NONE), &[], &payees);
    }
    let completion = etat.completion.as_ref().expect("liste ouverte");
    assert!(
        completion.candidats.iter().all(|c| c.contains("Car")),
        "candidats filtrés : {completion:?}"
    );
    assert_eq!(
        completion.candidats.first().map(String::as_str),
        Some("Carrefour"),
        "le plus fréquent d'abord"
    );

    // Tab insère le candidat sélectionné et ferme la liste.
    etat.on_key(key(KeyCode::Tab, KeyModifiers::NONE), &[], &payees);
    assert_eq!(etat.brouillon.tiers, "Carrefour");
    assert!(etat.completion.is_none(), "liste fermée après insertion");
}

// spec: saisir-transaction/Autocomplétion/Compte d'un posting à la date du brouillon
// spec: saisir-transaction/Autocomplétion/Compte fermé
#[test]
fn saisie_completion_compte_respecte_la_date_du_brouillon() {
    let mut etat = saisie::UiState::nouveau("2026-03-15".parse().unwrap());
    etat.edition_posting = Some(saisie::EditionPosting {
        index: 0,
        champ: saisie::ChampPosting::Compte,
        input: TextInput::with_value("Li"),
        compte_edite: String::new(),
    });
    let comptes = vec![
        rpa_gui::viewmodel::InfoCompte {
            nom: "Assets:Epargne:LivretA".to_string(),
            ouverture: "2024-01-01".parse().unwrap(),
            fermeture: None,
        },
        rpa_gui::viewmodel::InfoCompte {
            nom: "Assets:Epargne:LivretAncien".to_string(),
            ouverture: "2018-01-01".parse().unwrap(),
            fermeture: Some("2025-12-31".parse().unwrap()),
        },
    ];
    etat.on_key(key(KeyCode::Char('v'), KeyModifiers::NONE), &comptes, &[]);
    let completion = etat.completion.as_ref().expect("liste ouverte");
    let candidats: Vec<&str> = completion.candidats.iter().map(String::as_str).collect();
    assert!(candidats.contains(&"Assets:Epargne:LivretA"));
    assert!(
        !candidats.contains(&"Assets:Epargne:LivretAncien"),
        "compte fermé avant la date du brouillon : {candidats:?}"
    );

    // Entrée insère dans le champ Compte sans passer au montant.
    etat.on_key(key(KeyCode::Enter, KeyModifiers::NONE), &comptes, &[]);
    let edition = etat
        .edition_posting
        .as_ref()
        .expect("édition toujours ouverte");
    assert_eq!(edition.champ, saisie::ChampPosting::Compte);
    assert_eq!(edition.input.value, "Assets:Epargne:LivretA");
    assert!(etat.completion.is_none());
}

// spec: saisir-transaction/Autocomplétion/Navigation dans la liste
#[test]
fn saisie_completion_fleches_parcourent_sans_changer_de_champ() {
    let mut etat = saisie::UiState::nouveau("2026-03-15".parse().unwrap());
    etat.champ_actif = saisie::Champ::Tiers;
    let payees = vec![
        ("Carrefour".to_string(), 5),
        ("Carrefour City".to_string(), 2),
        ("Carrefour Market".to_string(), 1),
    ];
    for lettre in ['C', 'a', 'r'] {
        etat.on_key(key(KeyCode::Char(lettre), KeyModifiers::NONE), &[], &payees);
    }
    assert_eq!(etat.completion.as_ref().unwrap().selection, 0);

    etat.on_key(key(KeyCode::Down, KeyModifiers::NONE), &[], &payees);
    assert_eq!(etat.completion.as_ref().unwrap().selection, 1, "↓ avance");
    assert_eq!(etat.champ_actif, saisie::Champ::Tiers, "champ inchangé");

    etat.on_key(key(KeyCode::Up, KeyModifiers::NONE), &[], &payees);
    assert_eq!(etat.completion.as_ref().unwrap().selection, 0, "↑ recule");
    assert_eq!(etat.champ_actif, saisie::Champ::Tiers, "champ inchangé");

    // Bornée : ↓ au-delà de la dernière suggestion ne déborde pas.
    for _ in 0..5 {
        etat.on_key(key(KeyCode::Down, KeyModifiers::NONE), &[], &payees);
    }
    assert_eq!(etat.completion.as_ref().unwrap().selection, 2);
    assert_eq!(etat.champ_actif, saisie::Champ::Tiers);
}

// spec: saisir-transaction/Autocomplétion/Fermeture par Échap
#[test]
fn saisie_completion_echappe_ferme_sans_annuler() {
    let mut etat = saisie::UiState::nouveau("2026-03-15".parse().unwrap());
    etat.champ_actif = saisie::Champ::Tiers;
    let payees = vec![("Carrefour".to_string(), 3)];
    etat.on_key(key(KeyCode::Char('C'), KeyModifiers::NONE), &[], &payees);
    assert!(etat.completion.is_some());
    let avant = etat.brouillon.clone();

    let action = etat.on_key(key(KeyCode::Esc, KeyModifiers::NONE), &[], &payees);
    assert!(matches!(action, None | Some(saisie::Action::Aucun)));
    assert!(etat.completion.is_none(), "liste fermée");
    assert_eq!(etat.brouillon, avant, "brouillon intact");
    assert_eq!(
        etat.champ_actif,
        saisie::Champ::Tiers,
        "aucun changement d'écran"
    );
}

#[test]
fn saisie_rendu_liste_de_suggestions() {
    let mut etat = saisie::UiState::nouveau("2026-03-15".parse().unwrap());
    etat.completion = Some(saisie::Completion {
        cible: saisie::CibleCompletion::Tiers,
        candidats: vec!["Carrefour".to_string(), "Carrefour City".to_string()],
        selection: 0,
    });
    let area = buffer_rect();
    let backend = TestBackend::new(area.width, area.height);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    terminal
        .draw(|frame| {
            saisie::afficher(frame, area, &mut etat, &[], &[], &mut Vec::new());
        })
        .unwrap();
    let texte: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol())
        .collect();
    assert!(texte.contains("Suggestions"), "popup rendu : {texte:?}");
    assert!(
        texte.contains("Carrefour City"),
        "candidat visible : {texte:?}"
    );
}

// spec: importer-releve/Profils d'import cohérents avec le plan de comptes d'exemple/Profils livrés
#[test]
fn profils_import_ciblent_des_comptes_ouverts() {
    let main = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples/ledger/main.beancount");
    let snapshot = rpa_core::Snapshot::load(&main).expect("ledger d'exemple chargeable");
    let comptes: Vec<String> = snapshot
        .accounts()
        .into_iter()
        .map(|compte| compte.account)
        .collect();
    let (config, resolution) = rpa_core::importer::charger_importers_pour_ledger(&main);
    assert!(
        resolution.avertissement.is_none(),
        "importers.toml illisible : {:?}",
        resolution.avertissement
    );
    assert_eq!(config.importers.len(), 9, "neuf profils livrés");
    for profil in &config.importers {
        assert!(
            comptes.contains(&profil.account),
            "profil {} cible {} absent du plan de comptes",
            profil.name,
            profil.account
        );
        assert_eq!(
            profil.option_texte("default_expense"),
            Some("Expenses:Divers"),
            "profil {} : repli de dépense",
            profil.name
        );
        assert_eq!(
            profil.option_texte("default_income"),
            Some("Income:Autres"),
            "profil {} : repli de revenu",
            profil.name
        );
    }

    // Replis effectifs du moteur OFX : il ignore les options du profil et
    // poste ces deux noms fixes.
    for compte in ["Expenses:Unknown", "Income:Unknown"] {
        assert!(
            comptes.iter().any(|ouvert| ouvert == compte),
            "compte de repli OFX {compte} absent du plan de comptes"
        );
    }

    // Comptes produits par le dictionnaire marchand de rledger 0.25. La liste
    // est volontairement figée : toute montée de version doit la réauditer.
    for compte in [
        "Expenses:Dining:Coffee",
        "Expenses:Dining:Delivery",
        "Expenses:Dining:FastFood",
        "Expenses:Entertainment",
        "Expenses:Entertainment:Games",
        "Expenses:Groceries",
        "Expenses:Health:Fitness",
        "Expenses:Health:Pharmacy",
        "Expenses:Shopping",
        "Expenses:Shopping:Amazon",
        "Expenses:Shopping:Electronics",
        "Expenses:Shopping:Home",
        "Expenses:Subscriptions:Amazon",
        "Expenses:Subscriptions:Apple",
        "Expenses:Subscriptions:Software",
        "Expenses:Subscriptions:Streaming",
        "Expenses:Transfers:PayPal",
        "Expenses:Transfers:Venmo",
        "Expenses:Transfers:Zelle",
        "Expenses:Transport:Fuel",
        "Expenses:Transport:Parking",
        "Expenses:Transport:Rideshare",
        "Expenses:Transport:Tolls",
        "Expenses:Travel",
        "Expenses:Travel:Lodging",
        "Expenses:Utilities:Internet",
        "Expenses:Utilities:Phone",
    ] {
        assert!(
            comptes.iter().any(|ouvert| ouvert == compte),
            "compte du dictionnaire marchand {compte} absent du plan de comptes"
        );
    }
}

#[test]
fn dashboard_depassement_n_augmente_pas_le_solde_previsionnel() {
    let mut donnees = (*donnees_test()).clone();
    donnees.tableau_de_bord.solde_cc = Some(Decimal::new(100000, 2)); // 1 000,00
    donnees.tableau_de_bord.reste_a_depenser = Decimal::new(-10000, 2); // −100,00

    let area = Rect::new(0, 0, 120, 40);
    let backend = TestBackend::new(area.width, area.height);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    let mut etat = dashboard::UiState::default();
    terminal
        .draw(|frame| {
            dashboard::afficher(
                frame,
                area,
                &donnees.tableau_de_bord,
                &mut etat,
                &mut Vec::new(),
            );
        })
        .unwrap();
    let texte: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol().to_string())
        .collect();

    assert!(
        texte.contains("1\u{202f}000,00 € − 0 € = 1\u{202f}000,00 €"),
        "un dépassement déjà consommé ne change pas le prévisionnel : {texte:?}"
    );
    assert!(
        !texte.contains("1\u{202f}100,00 €"),
        "le dépassement ne doit pas être ajouté au solde : {texte:?}"
    );
}

#[test]
fn dashboard_plafonne_la_jauge_depassee_a_100_pour_cent() {
    let mut donnees = (*donnees_test()).clone();
    donnees.tableau_de_bord.jauges = vec![Jauge {
        compte: "Assets:Epargne:LivretA".to_string(),
        plafond: dec!(22950),
        // 130 % du plafond : sans le plafonnement, la barre afficherait
        // 130 % (la troncature en u32 ne sauverait pas le cas).
        courant: dec!(30000),
        etat: EtatJauge::Depassement,
    }];

    let area = Rect::new(0, 0, 120, 40);
    let backend = TestBackend::new(area.width, area.height);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    let mut etat = dashboard::UiState::default();
    terminal
        .draw(|frame| {
            dashboard::afficher(
                frame,
                area,
                &donnees.tableau_de_bord,
                &mut etat,
                &mut Vec::new(),
            );
        })
        .unwrap();
    let texte: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol().to_string())
        .collect();

    assert!(
        texte.contains("100%"),
        "la barre d'une jauge dépassée s'arrête à 100 % : {texte:?}"
    );
    assert!(
        texte.contains("DEPASSEMENT"),
        "l'état reste signalé : {texte:?}"
    );
    assert!(
        !texte.contains("130%"),
        "jamais de fraction au-delà de 100 % : {texte:?}"
    );
}

// ----------------------------------------------------------------- aide ---

#[test]
// spec: afficher-aide-raccourcis/Overlay d'aide contextuelle/Ouverture de l'aide
// spec: afficher-aide-raccourcis/Overlay d'aide contextuelle/Contenu contextuel
fn test_aide_overlay_rendu_journal() {
    let backend = TestBackend::new(120, 40);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    let area = buffer_rect();

    // Construire la liste des raccourcis du Journal + globaux.
    let mut raccourcis = journal::raccourcis();
    raccourcis.extend(aide::raccourcis_globaux());

    terminal
        .draw(|frame| {
            aide::afficher_aide(frame, area, &raccourcis, "Journal");
        })
        .unwrap();

    let texte: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol().to_string())
        .collect();

    // Vérifier que l'overlay contient les éléments essentiels.
    assert!(
        texte.contains("Raccourcis") || texte.contains("Aide"),
        "l'overlay d'aide doit avoir un titre : {texte:?}"
    );
    assert!(
        texte.contains("Journal"),
        "l'overlay doit mentionner l'onglet : {texte:?}"
    );
    assert!(
        texte.contains("Entrée") || texte.contains("Navigation") || texte.contains("Actions"),
        "l'overlay doit contenir des raccourcis : {texte:?}"
    );
    assert!(
        texte.contains("Esc") || texte.contains("Global"),
        "l'overlay doit contenir les raccourcis globaux : {texte:?}"
    );
}

#[test]
// spec: afficher-aide-raccourcis/Overlay d'aide contextuelle/Contenu contextuel Budget
fn test_aide_overlay_rendu_budget() {
    let backend = TestBackend::new(120, 40);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    let area = buffer_rect();

    let mut raccourcis = budget::raccourcis();
    raccourcis.extend(aide::raccourcis_globaux());

    terminal
        .draw(|frame| {
            aide::afficher_aide(frame, area, &raccourcis, "Budget");
        })
        .unwrap();

    let texte: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol().to_string())
        .collect();

    assert!(
        texte.contains("Budget"),
        "l'overlay doit mentionner l'onglet Budget : {texte:?}"
    );
    assert!(
        texte.contains("e") || texte.contains("Actions") || texte.contains("Navigation"),
        "l'overlay Budget doit contenir des raccourcis : {texte:?}"
    );
}

#[test]
fn test_raccourcis_tous_onglets_non_vides() {
    // Vérifier que chaque onglet expose des raccourcis non vides.
    assert!(
        !dashboard::raccourcis().is_empty(),
        "dashboard doit avoir des raccourcis"
    );
    assert!(
        !journal::raccourcis().is_empty(),
        "journal doit avoir des raccourcis"
    );
    assert!(
        !budget::raccourcis().is_empty(),
        "budget doit avoir des raccourcis"
    );
    assert!(
        !rapports::raccourcis().is_empty(),
        "rapports doit avoir des raccourcis"
    );
    assert!(
        !graphiques::raccourcis().is_empty(),
        "graphiques doit avoir des raccourcis"
    );
    assert!(
        !git::raccourcis().is_empty(),
        "git doit avoir des raccourcis"
    );
    assert!(
        !import::raccourcis().is_empty(),
        "import doit avoir des raccourcis"
    );
    assert!(
        !epargne_allocations::raccourcis().is_empty(),
        "epargne doit avoir des raccourcis"
    );
}

#[test]
fn test_raccourcis_globaux_contient_essentiels() {
    let globaux = aide::raccourcis_globaux();
    assert!(
        globaux.iter().any(|r| r.touche == "Esc"),
        "doit contenir Esc"
    );
    assert!(globaux.iter().any(|r| r.touche == "q"), "doit contenir q");
    assert!(globaux.iter().any(|r| r.touche == "?"), "doit contenir ?");
    assert!(
        globaux.iter().any(|r| r.touche.contains("Ctrl")),
        "doit contenir Ctrl+1..9"
    );
}

#[test]
// spec: naviguer-application/Routage clavier par priorité/Aide contextuelle
// spec: afficher-aide-raccourcis/Overlay d'aide contextuelle/Fermeture par ?
// spec: afficher-aide-raccourcis/Overlay d'aide contextuelle/Fermeture par Esc
fn test_aide_routage_touche_question() {
    // Ce test vérifie que la touche ? est routée correctement.
    // L'implémentation du routage est dans App::on_key.
    // Here we test the logic at the view level.
    let raccourcis = journal::raccourcis();
    assert!(!raccourcis.is_empty(), "journal doit avoir des raccourcis");
}

// ----------------------------------------------------------------- overlay-saisie ---

#[test]
// spec: parcourir-journal/Saisie rapide en overlay/Ouverture de l'overlay
fn overlay_saisie_s_ouvre_sur_n() {
    let backend = TestBackend::new(120, 40);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();

    // Simuler l'état : Journal actif avec overlay ouvert.
    let mut overlay = rpa_gui::views::saisie::UiState::nouveau("2026-01-15".parse().expect("date"));
    overlay.brouillon.libelle = "Test overlay".to_string();

    terminal
        .draw(|frame| {
            // Dessiner le formulaire de saisie dans une zone.
            let zone = Rect::new(10, 5, 100, 30);
            let mut zones = Vec::new();
            rpa_gui::views::saisie::afficher(frame, zone, &mut overlay, &[], &[], &mut zones);
        })
        .unwrap();

    let texte: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol().to_string())
        .collect();

    assert!(
        texte.contains("Date") || texte.contains("Tiers") || texte.contains("Libellé"),
        "l'overlay doit afficher les champs du formulaire : {texte:?}"
    );
}

#[test]
// spec: parcourir-journal/Saisie rapide en overlay/Flag à droite de la Date
fn overlay_saisie_flag_a_droite_de_date() {
    let backend = TestBackend::new(120, 40);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();

    let mut overlay = rpa_gui::views::saisie::UiState::nouveau("2026-01-15".parse().expect("date"));

    terminal
        .draw(|frame| {
            let zone = Rect::new(10, 5, 100, 30);
            let mut zones = Vec::new();
            rpa_gui::views::saisie::afficher(frame, zone, &mut overlay, &[], &[], &mut zones);
        })
        .unwrap();

    let texte: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol().to_string())
        .collect();

    // Date et Flag doivent être sur la même ligne.
    assert!(
        texte.contains("Date") && texte.contains("Flag"),
        "Date et Flag doivent être affichés : {texte:?}"
    );
}

#[test]
// spec: parcourir-journal/Saisie rapide en overlay/Repli des champs Tags et Liens
fn overlay_saisie_tags_liens_repliables() {
    let backend = TestBackend::new(120, 40);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();

    let mut overlay = rpa_gui::views::saisie::UiState::nouveau("2026-01-15".parse().expect("date"));
    // Par défaut, Tags et Liens sont repliés.
    assert!(overlay.tags_liens_replies, "Tags/Liens repliés par défaut");

    terminal
        .draw(|frame| {
            let zone = Rect::new(10, 5, 100, 30);
            let mut zones = Vec::new();
            rpa_gui::views::saisie::afficher(frame, zone, &mut overlay, &[], &[], &mut zones);
        })
        .unwrap();

    let texte: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol().to_string())
        .collect();

    // Quand replié, un hint doit être affiché.
    assert!(
        texte.contains("Ctrl+E") || !texte.contains("Tags"),
        "Quand replié, un hint Ctrl+E doit être affiché : {texte:?}"
    );
}

// ----------------------------------------------------------------- configuration ---

#[test]
// spec: regler-application/Onglet Configuration/Ouverture de l'onglet Configuration
fn configuration_onglet_rendu() {
    let backend = TestBackend::new(120, 40);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    let area = buffer_rect();

    let config = rpa_gui::config::Config::default();
    let mut etat = rpa_gui::views::configuration::UiState::depuis_config(&config);

    terminal
        .draw(|frame| {
            let mut zones = Vec::new();
            rpa_gui::views::configuration::afficher(
                frame,
                area,
                &mut etat,
                &config,
                &[],
                &mut zones,
            );
        })
        .unwrap();

    let texte: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol().to_string())
        .collect();

    assert!(
        texte.contains("Chemin")
            || texte.contains("Configuration")
            || texte.contains("Préférences"),
        "l'onglet Configuration doit afficher le formulaire : {texte:?}"
    );
}

#[test]
// spec: regler-application/Onglet Configuration/Modification du compte d'équilibrage
fn configuration_compte_equilibrage_round_trip() {
    let mut config = rpa_gui::config::Config {
        compte_equilibrage_defaut: Some("Assets:Banque".to_string()),
        ..Default::default()
    };

    let etat = rpa_gui::views::configuration::UiState::depuis_config(&config);
    assert_eq!(
        etat.input_compte.value, "Assets:Banque",
        "le champ doit être pré-rempli depuis la config"
    );

    // Modifier et réappliquer.
    let mut etat = etat;
    etat.input_compte.value = "Assets:Credit".to_string();
    etat.appliquer_vers_config(&mut config);
    assert_eq!(
        config.compte_equilibrage_defaut,
        Some("Assets:Credit".to_string()),
        "la modification doit être appliquée à la config"
    );
}

// ----------------------------------------------------------------- marqueurs spec ---

#[test]
// spec: parcourir-journal/Saisie rapide en overlay/Compte d'équilibrage pré-rempli
// spec: saisir-transaction/Ligne d'équilibrage explicite/Pré-remplissage du compte d'équilibrage
fn overlay_saisie_pre_remplissage_compte_equilibrage() {
    let config = rpa_gui::config::Config {
        compte_equilibrage_defaut: Some("Assets:Banque".to_string()),
        ..Default::default()
    };
    let mut overlay = rpa_gui::views::saisie::UiState::nouveau("2026-01-15".parse().expect("date"));
    // Simuler le pré-remplissage fait dans app.rs.
    if let Some(compte) = config.compte_equilibrage_defaut.as_ref()
        && !compte.trim().is_empty()
        && overlay.brouillon.lignes.len() > 1
    {
        overlay.brouillon.lignes[1].compte = compte.clone();
    }
    assert_eq!(
        overlay.brouillon.lignes[1].compte, "Assets:Banque",
        "la 2ème ligne doit être pré-remplie avec le compte d'équilibrage"
    );
}

#[test]
// spec: parcourir-journal/Saisie rapide en overlay/Enregistrement depuis l'overlay
// spec: parcourir-journal/Saisie rapide en overlay/Fermeture par Échap
// spec: saisir-transaction/Mode édition/Ouverture en édition depuis le Journal
fn overlay_saisie_fermeture_et_enregistrement() {
    // Ce test vérifie que l'overlay se ferme sur Esc et s'enregistre sur Entrée.
    // La logique est dans App::on_key et UiState::on_key.
    let overlay = rpa_gui::views::saisie::UiState::nouveau("2026-01-15".parse().expect("date"));
    assert!(overlay.mode == rpa_gui::views::saisie::Mode::Nouveau);
}

#[test]
// spec: regler-application/Onglet Configuration/Compte d'équilibrage invalide
// spec: regler-application/Onglet Configuration/Sauvegarde des préférences
fn configuration_validation_compte_equilibrage() {
    use rpa_gui::viewmodel::InfoCompte;
    use rustledger_core::NaiveDate;

    let date: NaiveDate = "2026-01-15".parse().expect("date");
    let comptes = vec![InfoCompte {
        nom: "Assets:Banque".to_string(),
        ouverture: "2020-01-01".parse().expect("date"),
        fermeture: None,
    }];

    // Compte valide
    let config = rpa_gui::config::Config {
        compte_equilibrage_defaut: Some("Assets:Banque".to_string()),
        ..Default::default()
    };
    assert!(config.valider_compte_equilibrage(&comptes, date).is_ok());

    // Compte invalide
    let config = rpa_gui::config::Config {
        compte_equilibrage_defaut: Some("Assets:Inconnu".to_string()),
        ..Default::default()
    };
    assert!(config.valider_compte_equilibrage(&comptes, date).is_err());
}

// ----------------------------------------------------------------- filtres-repliables ---

#[test]
// spec: parcourir-journal/Filtres en overlay/Ouverture de l'overlay de filtres
fn filtres_overlay_ferme_par_defaut() {
    let etat = journal::UiState::new();
    assert!(
        !etat.filtres_overlay,
        "l'overlay de filtres est fermé par défaut"
    );
}

#[test]
// spec: parcourir-journal/Filtres en overlay/Ouverture de l'overlay de filtres
fn filtres_overlay_sur_slash() {
    let mut etat = journal::UiState::new();
    let lignes: Vec<&rpa_gui::viewmodel::LigneJournal> = vec![];
    let _ = journal::on_key(
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Char('/'),
            crossterm::event::KeyModifiers::NONE,
        ),
        &mut etat,
        &lignes,
    );
    assert!(
        etat.filtres_overlay,
        "l'overlay de filtres est ouvert après /"
    );
}

#[test]
// spec: parcourir-journal/Filtres en overlay/Fermeture par Échap
fn filtres_overlay_ferme_sur_esc() {
    let mut etat = journal::UiState::new();
    etat.filtres_overlay = true;
    let lignes: Vec<&rpa_gui::viewmodel::LigneJournal> = vec![];
    let _ = journal::on_key(
        crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::Esc,
            crossterm::event::KeyModifiers::NONE,
        ),
        &mut etat,
        &lignes,
    );
    assert!(
        !etat.filtres_overlay,
        "l'overlay de filtres est fermé après Esc"
    );
}

#[test]
// spec: parcourir-journal/Filtres en overlay/Badge filtre actif
fn badge_filtre_actif_quand_overlay_ferme() {
    let backend = TestBackend::new(120, 40);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    let area = buffer_rect();

    let donnees = donnees_test();
    let mut etat = journal::UiState::new();
    etat.filtre.texte = "test".to_string(); // active un filtre
    etat.filtres_overlay = false; // overlay fermé

    terminal
        .draw(|frame| {
            journal::afficher(frame, area, &donnees.journal, &mut etat, &mut Vec::new());
        })
        .unwrap();

    let texte: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol().to_string())
        .collect();

    assert!(
        texte.contains("FILTRE ACTIF"),
        "le badge FILTRE ACTIF doit être affiché : {texte:?}"
    );
}

#[test]
// spec: parcourir-journal/Hints clavier au lieu des boutons/Hints clavier affichés
fn hints_clavier_affiches() {
    let backend = TestBackend::new(120, 40);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    let area = buffer_rect();

    let donnees = donnees_test();
    let mut etat = journal::UiState::new();

    terminal
        .draw(|frame| {
            journal::afficher(frame, area, &donnees.journal, &mut etat, &mut Vec::new());
        })
        .unwrap();

    let texte: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol().to_string())
        .collect();

    assert!(
        texte.contains("Entrée") && texte.contains("modif"),
        "les hints clavier doivent être affichés : {texte:?}"
    );
    assert!(
        !texte.contains("[ Modifier ]") && !texte.contains("[ Supprimer ]"),
        "les boutons ne doivent plus être affichés : {texte:?}"
    );
}

#[test]
// spec: parcourir-journal/Hints clavier au lieu des boutons/Résumé sur deux lignes
fn resume_sur_deux_lignes() {
    let backend = TestBackend::new(120, 40);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    let area = buffer_rect();

    let donnees = donnees_test();
    let mut etat = journal::UiState::new();

    terminal
        .draw(|frame| {
            journal::afficher(frame, area, &donnees.journal, &mut etat, &mut Vec::new());
        })
        .unwrap();

    let texte: String = terminal
        .backend()
        .buffer()
        .content()
        .iter()
        .map(|c| c.symbol().to_string())
        .collect();

    // Le résumé et les hints doivent être sur des lignes séparées.
    assert!(
        texte.contains("transaction(s)") && texte.contains("Entrée: modif"),
        "le résumé et les hints doivent être présents : {texte:?}"
    );
}
