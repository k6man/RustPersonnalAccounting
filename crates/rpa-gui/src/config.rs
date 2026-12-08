//! Préférences GUI persistées **hors ledger** (docs/ADR-005, décision 5) : un fichier TOML
//! local — `~/.config/RustPersonnalAccounting/config.toml` — ne contient que des
//! réglages applicatifs (chemin du vrai ledger, rollover par famille…).
//! Le ledger reste la seule source de vérité des données.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::Write as _;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Préférences de l'application.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    /// Chemin du `main.beancount` du vrai ledger (dernier échelon actif de
    /// la chaîne de résolution : argument > `RPA_LEDGER` > ce champ >
    /// exemple du dépôt). Absent = aucun vrai ledger configuré.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chemin_ledger: Option<PathBuf>,
    /// Profil d'import par défaut (nom du profil dans `importers.toml`,
    /// ex: `"bnp-csv"`). Absent = premier profil de la liste.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profil_import_defaut: Option<String>,
    /// Rollover activé par famille de postes (clé = compte de tête, ex.
    /// `Expenses:Enfants`). Absent = désactivé.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub rollover: BTreeMap<String, bool>,
    /// Chemin d'où cette config a été chargée (non sérialisé) : les
    /// modifications sont re-persistées à cet endroit.
    #[serde(skip)]
    pub chemin_charge: Option<PathBuf>,
    /// Le fichier chargé était illisible : toute sauvegarde est refusée
    /// jusqu'à correction ou suppression explicite (non sérialisé).
    #[serde(skip)]
    pub corrompu: bool,
}

impl Config {
    /// Chemin du fichier de préférences ; `None` si `$HOME` est absent
    /// (sandbox) — la config reste alors en mémoire, sans persistance.
    #[must_use]
    pub fn chemin() -> Option<PathBuf> {
        std::env::var_os("HOME").map(|home| {
            PathBuf::from(home)
                .join(".config")
                .join("RustPersonnalAccounting")
                .join("config.toml")
        })
    }

    /// Charge les préférences ; fichier absent ou illisible → défauts
    /// (l'interface doit toujours démarrer, jamais planter sur une config).
    #[must_use]
    pub fn charger() -> Self {
        Self::charger_de(Self::chemin().as_deref())
    }

    /// Variante testable (chemin injecté) : retenu comme chemin d'enregistrement.
    #[must_use]
    pub fn charger_de(chemin: Option<&std::path::Path>) -> Self {
        let Some(chemin) = chemin else {
            return Self::default();
        };
        let mut config = match std::fs::read_to_string(chemin) {
            Ok(texte) => match toml::from_str(&texte) {
                Ok(config) => config,
                Err(e) => {
                    // TOML corrompu : défauts silencieux évités — un diagnostic
                    // est émis au démarrage (l'UI peut l'afficher en flash/bannière).
                    eprintln!(
                        "⚠ préférences illisibles ({}) : {e} — valeurs par défaut utilisées",
                        chemin.display()
                    );
                    Self {
                        corrompu: true,
                        ..Self::default()
                    }
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Self::default(),
            Err(e) => {
                eprintln!(
                    "⚠ préférences illisibles ({}) : {e} — valeurs par défaut utilisées",
                    chemin.display()
                );
                Self {
                    corrompu: true,
                    ..Self::default()
                }
            }
        };
        config.chemin_charge = Some(chemin.to_path_buf());
        config
    }

    /// Persiste les préférences (crée `~/.config/RustPersonnalAccounting/` au besoin). Erreur
    /// retournée pour l'affichage (flash) — jamais de panique.
    pub fn sauver(&self) -> Result<(), String> {
        self.sauver_vers(self.chemin_charge.as_deref().or(Self::chemin().as_deref()))
    }

    /// Variante testable (chemin injecté).
    pub fn sauver_vers(&self, chemin: Option<&std::path::Path>) -> Result<(), String> {
        let Some(chemin) = chemin else {
            return Err("aucun répertoire personnel ($HOME) : préférences non \
                        persistées"
                .to_string());
        };
        if self.corrompu {
            return Err(format!(
                "préférences illisibles ({}) : corrigez ou supprimez le fichier avant toute \
                 sauvegarde",
                chemin.display()
            ));
        }
        let texte = toml::to_string_pretty(self)
            .map_err(|e| format!("sérialisation des préférences : {e}"))?;
        if let Some(parent) = chemin.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("création de {} : {e}", parent.display()))?;
        }
        // Écriture atomique : fichier temporaire caché + sync_all + rename,
        // afin qu'un crash ou une coupure ne laisse jamais un TOML tronqué
        // (et donc des préférences écrasées sans trace).
        // Compteur atomique : plusieurs écritures de config dans le même
        // processus ne doivent pas collider sur le même nom temporaire.
        let tmp_suffix = {
            static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        };
        let tmp = chemin.with_file_name(format!(
            ".{}.tmp-{tmp_suffix}",
            chemin
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("config"),
        ));
        {
            let mut file = File::create(&tmp)
                .map_err(|e| format!("création temporaire {} : {e}", tmp.display()))?;
            file.write_all(texte.as_bytes())
                .map_err(|e| format!("écriture temporaire {} : {e}", tmp.display()))?;
            file.sync_all()
                .map_err(|e| format!("synchronisation {} : {e}", tmp.display()))?;
        }
        fs::rename(&tmp, chemin).map_err(|e| {
            format!(
                "renommage de {} vers {} : {e}",
                tmp.display(),
                chemin.display()
            )
        })
    }

    /// Bascule le rollover d'une famille et persiste.
    pub fn basculer_rollover(&mut self, famille: &str) -> Result<(), String> {
        let actuel = self.rollover.get(famille).copied().unwrap_or(false);
        self.rollover.insert(famille.to_string(), !actuel);
        self.sauver()
    }

    /// Rollover actif pour une famille ?
    #[must_use]
    pub fn rollover_actif(&self, famille: &str) -> bool {
        self.rollover.get(famille).copied().unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chemin_temporaire(nom: &str) -> PathBuf {
        // Compteur atomique : les tests tournent en parallèle dans le même
        // processus et l'horloge murale (résolution ~µs sur macOS) ne suffit
        // pas à distinguer deux appels simultanés.
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        std::env::temp_dir().join(format!("rpa-config-{nom}-{seq}.toml"))
    }

    #[test]
    fn round_trip_toml() {
        let mut config = Config::default();
        config.rollover.insert("Expenses:Enfants".to_string(), true);
        config.rollover.insert("Assets:Epargne".to_string(), true);
        config.profil_import_defaut = Some("bnp-csv".to_string());

        let chemin = chemin_temporaire("test");
        config.sauver_vers(Some(&chemin)).expect("sauvegarde");
        let relu = Config::charger_de(Some(&chemin));
        assert_eq!(relu.rollover, config.rollover);
        assert!(relu.rollover_actif("Expenses:Enfants"));
        assert!(!relu.rollover_actif("Expenses:Transport"));
        assert_eq!(relu.profil_import_defaut, Some("bnp-csv".to_string()));
        let _ = std::fs::remove_file(&chemin);
    }

    // spec: regler-application/Écriture atomique et démarrage tolérant/TOML corrompu
    #[test]
    fn fichier_absent_ou_corrompu_defauts() {
        // Fichier absent : les défauts s'appliquent, mais rien n'est signalé.
        let absent = chemin_temporaire("absent");
        let config = Config::charger_de(Some(&absent));
        assert!(!config.corrompu, "un fichier absent n'est pas une erreur");
        assert!(config.rollover.is_empty());
        assert!(config.chemin_ledger.is_none());
        assert!(config.profil_import_defaut.is_none());

        // TOML invalide : défauts **et** diagnostic. Le drapeau `corrompu`
        // porte ce diagnostic : l'application le convertit en bandeau
        // d'erreur au démarrage (le message stderr, lui, n'est pas capturable).
        let casse = chemin_temporaire("casse");
        std::fs::write(&casse, "=== pas du toml ===").unwrap();
        let config = Config::charger_de(Some(&casse));
        assert!(config.corrompu, "TOML invalide signalé");
        assert!(config.rollover.is_empty(), "valeurs par défaut");
        assert!(config.chemin_ledger.is_none());
        assert!(config.profil_import_defaut.is_none());
        let _ = std::fs::remove_file(&casse);

        // Illisible sans être du TOML (un dossier) : la branche d'erreur
        // d'E/S, distincte du parse, produit le même diagnostic.
        let dossier = chemin_temporaire("dossier");
        std::fs::create_dir_all(&dossier).unwrap();
        let config = Config::charger_de(Some(&dossier));
        assert!(config.corrompu, "chemin illisible signalé");
        assert!(config.rollover.is_empty());
        let _ = std::fs::remove_dir_all(&dossier);

        // Sans $HOME, la config reste en mémoire sans diagnostic.
        let sans_home = Config::charger_de(None);
        assert!(!sans_home.corrompu);
        assert!(sans_home.rollover.is_empty());
    }

    // spec: regler-application/Contenu limité aux réglages/Bascule du rollover
    #[test]
    fn bascule_persiste_au_chemin_charge() {
        let chemin = chemin_temporaire("bascule");
        let mut config = Config::charger_de(Some(&chemin));
        config.basculer_rollover("Assets:Epargne").expect("bascule");

        // Le réglage est dans le fichier, pas seulement en mémoire : on relit
        // le TOML écrit et on y cherche la famille.
        let valeurs = relu_toml(&chemin);
        assert_eq!(
            famille_rollover(&valeurs, "Assets:Epargne"),
            Some(true),
            "famille basculée écrite dans le TOML"
        );
        assert!(Config::charger_de(Some(&chemin)).rollover_actif("Assets:Epargne"));

        config.basculer_rollover("Assets:Epargne").expect("bascule");
        let valeurs = relu_toml(&chemin);
        assert_eq!(
            famille_rollover(&valeurs, "Assets:Epargne"),
            Some(false),
            "la seconde bascule est écrite aussi"
        );
        assert!(!Config::charger_de(Some(&chemin)).rollover_actif("Assets:Epargne"));
        let _ = std::fs::remove_file(&chemin);
    }

    /// Relit un fichier TOML et vérifie qu'il est valide.
    fn relu_toml(chemin: &std::path::Path) -> toml::Value {
        let texte = std::fs::read_to_string(chemin).expect("TOML écrit");
        toml::from_str(&texte).unwrap_or_else(|e| panic!("TOML invalide ({e}) : {texte:?}"))
    }

    /// Valeur écrite pour une famille sous `[rollover]`, si présente.
    fn famille_rollover(valeurs: &toml::Value, famille: &str) -> Option<bool> {
        valeurs
            .get("rollover")
            .and_then(toml::Value::as_table)
            .and_then(|table| table.get(famille))
            .and_then(toml::Value::as_bool)
    }

    #[test]
    fn chemin_ledger_round_trip() {
        let config = Config {
            chemin_ledger: Some(PathBuf::from("/Users/foyer/LedgerFoyer/main.beancount")),
            ..Config::default()
        };

        let chemin = chemin_temporaire("vrailedger");
        config.sauver_vers(Some(&chemin)).expect("sauvegarde");
        let relu = Config::charger_de(Some(&chemin));
        assert_eq!(relu.chemin_ledger, config.chemin_ledger);
        let _ = std::fs::remove_file(&chemin);
    }

    #[test]
    fn config_corrompue_n_est_pas_ecrasee() {
        // spec: regler-application/Écriture atomique et démarrage tolérant/TOML corrompu non écrasé
        let chemin = chemin_temporaire("corrompue");
        std::fs::write(&chemin, "ceci n'est pas du toml = [").expect("écriture");
        let avant = std::fs::read_to_string(&chemin).expect("relecture");

        let config = Config::charger_de(Some(&chemin));
        assert!(config.corrompu, "le fichier illisible est marqué");
        assert!(
            config.sauver_vers(Some(&chemin)).is_err(),
            "la sauvegarde est refusée"
        );
        assert_eq!(
            std::fs::read_to_string(&chemin).expect("relecture"),
            avant,
            "le fichier fautif reste intact"
        );
        let _ = std::fs::remove_file(&chemin);
    }

    #[test]
    fn profil_import_defaut_round_trip() {
        // spec: regler-application/Contenu limité aux réglages/Profil d'import par défaut
        let config = Config {
            profil_import_defaut: Some("bnp-csv".to_string()),
            ..Config::default()
        };

        let chemin = chemin_temporaire("profil-defaut");
        config.sauver_vers(Some(&chemin)).expect("sauvegarde");
        let relu = Config::charger_de(Some(&chemin));
        assert_eq!(relu.profil_import_defaut, Some("bnp-csv".to_string()));
        let _ = std::fs::remove_file(&chemin);
    }
}
