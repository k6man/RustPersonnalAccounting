//! Filtres du journal et pagination (pur, testé — aucune dépendance egui).

use rust_decimal::Decimal;
use rustledger_core::NaiveDate;

use crate::viewmodel::LigneJournal;

/// Filtres du journal. Les chaînes viennent de la saisie utilisateur ; les
/// comparaisons sont insensibles à la casse.
///
/// Les bornes de date et de montant conservent le **texte saisi** : le filtre
/// ne s'applique qu'une fois la valeur complète et valide, sans effacer une
/// frappe en cours (`2026-0`, `1 234,56`).
#[derive(Debug, Clone, Default)]
pub struct JournalFilter {
    /// Recherche plein texte (tiers + libellé).
    pub texte: String,
    /// Préfixe de compte (n'importe quelle ligne de l'écriture).
    pub compte: String,
    /// Tag exact (sans `#`).
    pub tag: String,
    /// Borne basse de date, texte ISO (`AAAA-MM-JJ`).
    pub date_min: String,
    /// Borne haute de date, texte ISO (`AAAA-MM-JJ`).
    pub date_max: String,
    /// Borne basse de montant (valeur absolue principale) ; virgule décimale
    /// et séparateurs de milliers acceptés.
    pub montant_min: String,
    /// Borne haute de montant, mêmes tolérances.
    pub montant_max: String,
}

impl JournalFilter {
    /// `true` si au moins un filtre est actif (affichage de l'état).
    ///
    /// Une borne incomplète ou invalide ne rend pas le filtre actif : elle est
    /// ignorée tant qu'elle n'est pas une valeur exploitable.
    #[must_use]
    pub fn actif(&self) -> bool {
        !self.texte.trim().is_empty()
            || !self.compte.trim().is_empty()
            || !self.tag.trim().is_empty()
            || self.date_min_option().is_some()
            || self.date_max_option().is_some()
            || self.montant_min_option().is_some()
            || self.montant_max_option().is_some()
    }

    /// Borne de date basse effective (`None` tant que la saisie est
    /// incomplète ou invalide).
    #[must_use]
    pub fn date_min_option(&self) -> Option<NaiveDate> {
        date_optionnelle(&self.date_min)
    }

    /// Borne de date haute effective.
    #[must_use]
    pub fn date_max_option(&self) -> Option<NaiveDate> {
        date_optionnelle(&self.date_max)
    }

    /// Borne de montant basse effective.
    #[must_use]
    pub fn montant_min_option(&self) -> Option<Decimal> {
        montant_optionnel(&self.montant_min)
    }

    /// Borne de montant haute effective.
    #[must_use]
    pub fn montant_max_option(&self) -> Option<Decimal> {
        montant_optionnel(&self.montant_max)
    }

    /// L'écriture passe-t-elle tous les filtres actifs ?
    #[must_use]
    pub fn correspond(&self, ligne: &LigneJournal) -> bool {
        let texte = self.texte.trim().to_lowercase();
        if !texte.is_empty() {
            let dans_tiers = ligne
                .tiers
                .as_ref()
                .is_some_and(|t| t.to_lowercase().contains(&texte));
            let dans_libelle = ligne.libelle.to_lowercase().contains(&texte);
            if !dans_tiers && !dans_libelle {
                return false;
            }
        }

        let compte = self.compte.trim().to_lowercase();
        if !compte.is_empty()
            && !ligne
                .lignes_posting
                .iter()
                .any(|p| p.compte.to_lowercase().starts_with(&compte))
        {
            return false;
        }

        let tag = self.tag.trim().trim_start_matches('#');
        if !tag.is_empty() && !ligne.tags.iter().any(|t| t.eq_ignore_ascii_case(tag)) {
            return false;
        }

        if let Some(min) = self.date_min_option()
            && ligne.date < min
        {
            return false;
        }
        if let Some(max) = self.date_max_option()
            && ligne.date > max
        {
            return false;
        }

        let montant_min = self.montant_min_option();
        let montant_max = self.montant_max_option();
        if montant_min.is_some() || montant_max.is_some() {
            let Some(montant) = ligne.montant else {
                return false;
            };
            if let Some(min) = montant_min
                && montant < min
            {
                return false;
            }
            if let Some(max) = montant_max
                && montant > max
            {
                return false;
            }
        }

        true
    }
}

/// Pagination du tableau journal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pagination {
    /// Page courante, à partir de 0.
    pub page: usize,
    pub par_page: usize,
}

impl Default for Pagination {
    fn default() -> Self {
        Self {
            page: 0,
            par_page: 100,
        }
    }
}

impl Pagination {
    /// Nombre de pages (≥ 1, même pour un journal vide).
    #[must_use]
    pub fn pages(&self, total: usize) -> usize {
        ((total / self.par_page) + usize::from(!total.is_multiple_of(self.par_page))).max(1)
    }

    /// Intervalle [début, fin) affiché, borné au total réel.
    #[must_use]
    pub fn tranche(&self, total: usize) -> (usize, usize) {
        let pages = self.pages(total);
        let page = self.page.min(pages.saturating_sub(1));
        let debut = page * self.par_page;
        let fin = (debut + self.par_page).min(total);
        (debut, fin)
    }

    /// Se cale sur la dernière page si la pagination se resserre.
    pub fn borner(&mut self, total: usize) {
        self.page = self.page.min(self.pages(total).saturating_sub(1));
    }
}

/// Parse une date ISO (`AAAA-MM-JJ`) ; chaîne vide → `None` (filtre off).
#[must_use]
pub fn date_optionnelle(texte: &str) -> Option<NaiveDate> {
    let texte = texte.trim();
    if texte.is_empty() {
        return None;
    }
    texte.parse().ok()
}

/// Parse un montant décimal saisi à la française : virgule décimale et
/// séparateurs de milliers (espaces, y compris insécables) acceptés ;
/// chaîne vide ou invalide → `None` (filtre off).
#[must_use]
pub fn montant_optionnel(texte: &str) -> Option<Decimal> {
    let compact: String = texte.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.is_empty() {
        return None;
    }
    // Une seule virgule = séparateur décimal ; plusieurs = saisie invalide.
    let normalise = if compact.matches(',').count() == 1 {
        compact.replace(',', ".")
    } else {
        compact
    };
    normalise.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ligne_exemple() -> LigneJournal {
        LigneJournal {
            index: 7,
            date: "2026-03-15".parse().unwrap(),
            flag: '*',
            tiers: Some("Carrefour City".to_string()),
            libelle: "Courses de la semaine".to_string(),
            lignes_posting: vec![
                crate::viewmodel::PostingVue {
                    compte: "Expenses:Alimentation:Courses".to_string(),
                    montant: Some(("38.42".parse().unwrap(), "EUR".to_string())),
                    prix: None,
                    cout: None,
                    ..Default::default()
                },
                crate::viewmodel::PostingVue {
                    compte: "Assets:Banque:CompteCourant".to_string(),
                    montant: Some(("-38.42".parse().unwrap(), "EUR".to_string())),
                    prix: None,
                    cout: None,
                    ..Default::default()
                },
            ],
            categories: "Expenses:Alimentation:Courses".to_string(),
            tags: vec!["courses".to_string()],
            liens: vec![],
            fichier: "ledger/transactions/2026/03.beancount".to_string(),
            ligne: 42,
            montant: Some("38.42".parse().unwrap()),
        }
    }

    #[test]
    fn filtre_inactif_passe_tout() {
        assert!(JournalFilter::default().correspond(&ligne_exemple()));
        assert!(!JournalFilter::default().actif());
    }

    #[test]
    fn filtre_texte_insensible_a_la_casse() {
        let filtre = |texte: &str| JournalFilter {
            texte: texte.to_string(),
            ..JournalFilter::default()
        };
        assert!(filtre("CARREFOUR").correspond(&ligne_exemple()));
        assert!(filtre(" courses").correspond(&ligne_exemple()));
        assert!(!filtre("scarabée").correspond(&ligne_exemple()));
    }

    #[test]
    fn filtre_compte_prefixe_et_tag() {
        let filtre = |compte: &str, tag: &str| JournalFilter {
            compte: compte.to_string(),
            tag: tag.to_string(),
            ..JournalFilter::default()
        };
        assert!(filtre("Expenses:Alimentation", "").correspond(&ligne_exemple()));
        assert!(filtre("", "#Courses").correspond(&ligne_exemple()));
        assert!(!filtre("", "vacances").correspond(&ligne_exemple()));
    }

    #[test]
    fn filtre_dates_et_montants() {
        let filtre = |min: &str, max: &str, m_min: &str, m_max: &str| JournalFilter {
            date_min: min.to_string(),
            date_max: max.to_string(),
            montant_min: m_min.to_string(),
            montant_max: m_max.to_string(),
            ..JournalFilter::default()
        };
        assert!(filtre("2026-03-01", "2026-03-31", "30", "50,00").correspond(&ligne_exemple()));
        assert!(!filtre("2026-03-01", "2026-03-31", "50", "").correspond(&ligne_exemple()));
        assert!(!filtre("2026-04-01", "", "", "").correspond(&ligne_exemple()));
    }

    #[test]
    fn pagination_bornes_et_pages() {
        let mut pagination = Pagination {
            page: 0,
            par_page: 100,
        };
        assert_eq!(pagination.pages(0), 1);
        assert_eq!(pagination.pages(250), 3);
        assert_eq!(pagination.tranche(250), (0, 100));
        pagination.page = 2;
        assert_eq!(pagination.tranche(250), (200, 250));
        pagination.page = 9;
        pagination.borner(250);
        assert_eq!(pagination.page, 2, "reborde sur la dernière page");
    }

    #[test]
    fn parsers_souplement_tapes() {
        assert_eq!(date_optionnelle(""), None);
        assert_eq!(
            date_optionnelle("2026-03-15"),
            Some("2026-03-15".parse().unwrap())
        );
        assert_eq!(date_optionnelle("pas une date"), None);
        assert_eq!(montant_optionnel(""), None);
        assert_eq!(montant_optionnel("38,42"), Some("38.42".parse().unwrap()));
        assert_eq!(montant_optionnel("abc"), None);
    }

    // spec: parcourir-journal/Filtres du journal/Date en cours de frappe
    #[test]
    fn borne_date_incomplete_reste_en_saisie_et_inactive() {
        let filtre = JournalFilter {
            date_min: "2026-0".to_string(),
            ..JournalFilter::default()
        };
        assert_eq!(filtre.date_min, "2026-0", "le texte saisi est conservé");
        assert_eq!(filtre.date_min_option(), None, "borne inactive");
        assert!(!filtre.actif(), "une borne incomplète n'est pas active");
        assert!(
            filtre.correspond(&ligne_exemple()),
            "aucune transaction masquée tant que la date est incomplète"
        );

        let filtre = JournalFilter {
            date_min: "2026-03-01".to_string(),
            ..JournalFilter::default()
        };
        assert!(filtre.actif(), "date complète : borne active");
    }

    // spec: parcourir-journal/Filtres du journal/Montant avec virgule et milliers
    #[test]
    fn montant_virgule_et_separateurs_de_milliers() {
        assert_eq!(
            montant_optionnel("1 234,56"),
            Some("1234.56".parse().unwrap())
        );
        assert_eq!(
            montant_optionnel("1\u{a0}234,56"),
            Some("1234.56".parse().unwrap()),
            "espace insécable de milliers"
        );
        assert_eq!(
            montant_optionnel("1\u{202f}234,56"),
            Some("1234.56".parse().unwrap())
        );

        let filtre = JournalFilter {
            montant_min: "1 234,56".to_string(),
            ..JournalFilter::default()
        };
        assert!(!filtre.correspond(&ligne_exemple()), "38,42 < 1234,56");
    }

    // spec: parcourir-journal/Filtres du journal/Borne invalide
    #[test]
    fn borne_invalide_inactive_sans_masquer() {
        let filtre = JournalFilter {
            date_min: "hier".to_string(),
            montant_max: "1,2,3".to_string(),
            ..JournalFilter::default()
        };
        assert!(!filtre.actif());
        assert!(filtre.correspond(&ligne_exemple()));
    }

    // spec: parcourir-journal/Filtres du journal/Filtre combiné
    #[test]
    fn filtre_combine_texte_et_date() {
        let filtre = JournalFilter {
            texte: "courses".to_string(),
            date_min: "2026-03-01".to_string(),
            date_max: "2026-03-31".to_string(),
            ..JournalFilter::default()
        };
        assert!(filtre.correspond(&ligne_exemple()));
        let filtre = JournalFilter {
            date_min: "2026-04-01".to_string(),
            ..filtre
        };
        assert!(!filtre.correspond(&ligne_exemple()));
    }
}
