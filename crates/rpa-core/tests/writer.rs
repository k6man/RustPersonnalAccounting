//! Suite d'écriture : append / replace / remove sur une **copie scratch** du
//! ledger échantillon. Garanties vérifiées : ordre chronologique des blocs,
//! création des fichiers mensuels, soldes après mutation, refus des écritures
//! invalides (pré-vérification, fichier intouchable).

mod common;

use rpa_core::{
    Snapshot, Through, append_transaction, append_transactions, monthly_file, remove_transaction,
    replace_transaction,
};
use rust_decimal_macros::dec;
use rustledger_core::{Amount, NaiveDate, Posting, Transaction};

use common::ledger_copy;

/// Change le répertoire courant pour la durée du test (le processus est
/// partagé par les tests : les autres n'utilisent que des chemins absolus) et
/// le rétablit même en cas de panic.
struct RepertoireCourant(std::path::PathBuf);

impl Drop for RepertoireCourant {
    fn drop(&mut self) {
        let _ = std::env::set_current_dir(&self.0);
    }
}

/// Courses d'exemple : Restaurants +X EUR / CompteCourant -X EUR, datées
/// d'avril (après le contrôle `balance` du 2026-04-01, donc sans casser les
/// assertions du ledger — sauf dans le test dédié).
fn courses(day: &str, amount: impl Into<rust_decimal::Decimal>, narration: &str) -> Transaction {
    let amount = amount.into();
    Transaction::new(day.parse().expect("date ISO"), narration)
        .with_flag('*')
        .with_payee("Carrefour City")
        .with_synthesized_posting(Posting::new(
            "Expenses:Alimentation:Restaurants",
            Amount::new(amount, "EUR"),
        ))
        .with_synthesized_posting(Posting::new(
            "Assets:Banque:CompteCourant",
            Amount::new(-amount, "EUR"),
        ))
}

/// Métadonnées et commentaires de posting : le writer les écrit dans le
/// fichier mensuel, et le rechargement les retrouve. Le scénario parle de
/// l'enregistrement, pas de la simple conversion en `Transaction`.
#[test]
fn ecriture_conserve_metadonnees_et_commentaires_de_posting() {
    // spec: saisir-transaction/Fidélité de l'édition/Métadonnées et commentaires conservés
    use rustledger_core::{Directive, MetaMap, MetaValue, PostingComments};

    let main = ledger_copy();
    let root = main.parent().unwrap().parent().unwrap().to_path_buf();
    let base = Snapshot::load(&main).expect("copie valide");

    let mut premier = Posting::new(
        "Expenses:Alimentation:Restaurants",
        Amount::new(dec!(21.50), "EUR"),
    );
    let mut meta = MetaMap::default();
    meta.insert(
        "idon".to_string(),
        MetaValue::String("2026-0001".to_string()),
    );
    premier.meta = meta;
    // Le formateur écrit le texte du commentaire tel quel : le `;` en fait
    // partie, comme après relecture d'un fichier existant.
    premier.comments = PostingComments::from_parts(
        vec!["; achat note".to_string()],
        vec!["; fin de ligne".to_string()],
    );
    let txn = Transaction::new("2026-04-12".parse().expect("date ISO"), "Dejeuner annote")
        .with_flag('*')
        .with_synthesized_posting(premier)
        .with_synthesized_posting(Posting::new(
            "Assets:Banque:CompteCourant",
            Amount::new(dec!(-21.50), "EUR"),
        ));

    let apres = append_transaction(&base, &txn).expect("écriture valide");
    assert!(apres.is_valid(), "revalidation : {:?}", apres.errors());

    let fichier = common::monthly(&main, 2026, 4);
    assert!(
        fichier.contains("idon: \"2026-0001\""),
        "métadonnée écrite dans le fichier :\n{fichier}"
    );
    assert!(
        fichier.contains("achat note") && fichier.contains("fin de ligne"),
        "commentaires écrits dans le fichier :\n{fichier}"
    );

    // Rechargement : la transaction relue porte toujours ses annotations.
    let relu = Snapshot::load(&main).expect("rechargement");
    let transaction = relu
        .entries()
        .iter()
        .find_map(|entree| match &entree.value {
            Directive::Transaction(t) if t.narration.as_str() == "Dejeuner annote" => Some(t),
            _ => None,
        })
        .expect("transaction relue dans le ledger scratch");
    let posting = &transaction.postings[0].value;
    assert_eq!(
        posting.meta.get("idon"),
        Some(&MetaValue::String("2026-0001".to_string())),
        "métadonnée relue : {:?}",
        posting.meta
    );
    assert_eq!(
        posting.comments.leading(),
        ["; achat note".to_string()],
        "commentaire précédent relu"
    );
    assert_eq!(
        posting.comments.trailing(),
        ["; fin de ligne".to_string()],
        "commentaire de fin relu"
    );

    common::cleanup(&root);
}

#[test]
fn append_replace_remove_boucle_complete() {
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();
    let base = Snapshot::load(&main).expect("copie valide");

    // --- Append le 2026-04-10 : créé le fichier mensuel d'avril ---------
    let first = courses("2026-04-10", dec!(25.00), "Courses d'avril");
    let after_append = append_transaction(&base, &first).expect("append valide");
    assert!(
        after_append.is_valid(),
        "revalidation : {:?}",
        after_append.errors()
    );
    let cc = |s: &Snapshot| {
        s.balance_of(
            "Assets:Banque:CompteCourant",
            "2026-04-10".parse().unwrap(),
            Through::EndOfDay,
        )
        .unwrap()
    };
    assert_eq!(
        cc(&after_append).and_then(|m| m.get("EUR").copied()),
        Some(dec!(6852.39)),
        "CC : 6877.39 - 25.00"
    );
    assert!(common::monthly(&main, 2026, 4).contains("Courses d'avril"));

    // --- Remplacement sur place (même date) -----------------------------
    let correction = courses("2026-04-10", dec!(50.00), "Courses d'avril corrigées");
    let index = index_of(&after_append, first.date).expect("index de la transaction ajoutée");
    let after_replace =
        replace_transaction(&after_append, index, &correction).expect("remplacement même date");
    assert_eq!(
        cc(&after_replace).and_then(|m| m.get("EUR").copied()),
        Some(dec!(6827.39))
    );

    // --- Remove : retour au solde de contrôle ----------------------------
    let index = index_of(&after_replace, first.date).expect("index toujours présent");
    let after_remove = remove_transaction(&after_replace, index).expect("suppression");
    assert!(after_remove.is_valid());
    assert_eq!(
        cc(&after_remove),
        Some(
            [("EUR", dec!(6877.39))]
                .into_iter()
                .map(|(c, v)| (c.to_string(), v))
                .collect()
        ),
        "retour au solde de contrôle du 2026-04-01"
    );
    assert!(!common::monthly(&main, 2026, 4).contains("Carrefour"));

    // (le scratch est supprimé en fin de test)
    common::cleanup(&scratch);
}

#[test]
fn insertion_en_ordre_chronologique() {
    // spec: garantir-integrite-ecritures/Écriture canonique et chirurgicale/Ajout d'une transaction
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();
    let base = Snapshot::load(&main).expect("copie valide");

    let mid = append_transaction(&base, &courses("2026-04-15", dec!(10.00), "Paiement du 15"))
        .expect("insertion valide");
    let later =
        append_transaction(&mid, &courses("2026-04-20", dec!(5.00), "Paiement du 20")).expect("ok");
    let early = append_transaction(&later, &courses("2026-04-05", dec!(7.50), "Paiement du 05"))
        .expect("ok");
    assert!(early.is_valid());

    let text = common::monthly(&main, 2026, 4);
    let pos_05 = text.find("Paiement du 05").expect("bloc du 05 présent");
    let pos_15 = text.find("Paiement du 15").expect("bloc du 15 présent");
    let pos_20 = text.find("Paiement du 20").expect("bloc du 20 présent");
    assert!(pos_05 < pos_15 && pos_15 < pos_20, "blocs triés par date");

    // Toute ligne `2026-MM-JJ` en tête de directive est non décroissante.
    let mut last = "0000-00-00".to_string();
    for line in text.lines().filter(|l| l.starts_with("2026-")) {
        assert!(
            &line[..10] >= last.as_str(),
            "{:?} arrive après {:?}",
            &line[..10],
            last
        );
        last = line[..10].to_string();
    }

    common::cleanup(&scratch);
}

#[test]
fn vue_transaction_desequilibree_refusee_et_fichier_intact() {
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();
    let base = Snapshot::load(&main).expect("copie valide");

    let mut broken = courses("2026-04-25", dec!(100.00), "Fausse transaction");
    if let Some(posting) = broken.postings.first_mut()
        && let Some(rustledger_core::IncompleteAmount::Complete(units)) = posting.units.as_mut()
    {
        units.number = dec!(99.99);
    }

    let failure = append_transaction(&base, &broken);
    assert!(failure.is_err(), "l'écriture déséquilibrée est refusée");

    // Le fichier mensuel d'avril n'existait pas et n'a pas été créé.
    let target = monthly_file(&main, "2026-04-25".parse().unwrap());
    assert!(!target.exists(), "fichier intouché en cas d'échec");

    common::cleanup(&scratch);
}

#[test]
fn casser_une_assertion_balance_est_refuse() {
    // Une mutation datée AVANT le contrôle du 2026-04-01 casse l'assertion
    // du ledger : la pré-vérification doit la refuser, même si l'écriture
    // est parfaitement équilibrée.
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();
    let base = Snapshot::load(&main).expect("copie valide");

    let mars = courses("2026-03-20", dec!(10.00), "Écriture historique");
    assert!(
        append_transaction(&base, &mars).is_err(),
        "casser une assertion balance est refusé"
    );

    common::cleanup(&scratch);
}

// spec: garantir-integrite-ecritures/Pré-vérification sur copie scratch/Écriture introduisant une erreur
#[test]
fn transaction_vers_compte_ferme_refusee_et_fichier_intact() {
    let root = common::scratch_vide();
    let main = root.join("main.beancount");
    let contenu = concat!(
        "option \"operating_currency\" \"EUR\"\n\n",
        "2026-01-01 open Assets:CC\n",
        "2026-01-01 open Expenses:X\n",
        "2026-02-01 close Assets:CC\n",
    );
    std::fs::write(&main, contenu).expect("ledger de test");
    let base = Snapshot::load(&main).expect("ledger de test chargeable");
    assert!(base.is_valid(), "{:?}", base.errors());

    let transaction = Transaction::new("2026-03-10".parse().expect("date ISO"), "Compte fermé")
        .with_flag('*')
        .with_synthesized_posting(Posting::new("Expenses:X", Amount::new(dec!(10.00), "EUR")))
        .with_synthesized_posting(Posting::new("Assets:CC", Amount::new(dec!(-10.00), "EUR")));

    assert!(
        append_transaction(&base, &transaction).is_err(),
        "écrire sur un compte fermé est refusé"
    );
    assert_eq!(
        std::fs::read_to_string(&main).expect("relecture"),
        contenu,
        "le ledger réel reste inchangé"
    );
    assert!(
        !monthly_file(&main, "2026-03-10".parse().expect("date")).exists(),
        "aucun fichier mensuel partiel n'est créé"
    );

    common::cleanup(&root);
}

#[test]
fn replace_changement_de_date_une_seule_mutation() {
    // spec: garantir-integrite-ecritures/Atomicité et revalidation/Remplacement avec changement de date
    // Régression : un remplacement à date changée est **une seule** mutation
    // (retrait + réinsertion pré-vérifiés ensemble) — plus la cascade
    // remove puis append de deux cycles indépendants.
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();
    let base = Snapshot::load(&main).expect("copie valide");

    // Cas 1 — changement de jour dans le même fichier mensuel : le bloc est
    // retiré puis réinséré à sa place triée, patch composé.
    let txn = courses("2026-04-20", dec!(12.00), "Repas du 20");
    let snap = append_transaction(&base, &txn).expect("append valide");
    let index = index_of(&snap, "2026-04-20".parse().unwrap()).expect("index du Repas du 20");
    let apres = replace_transaction(
        &snap,
        index,
        &courses("2026-04-12", dec!(12.00), "Repas du 12"),
    )
    .expect("replace intra-mois");
    assert!(apres.is_valid(), "{:?}", apres.errors());

    let texte = common::monthly(&main, 2026, 4);
    assert!(!texte.contains("Repas du 20"), "ancien bloc retiré");
    assert!(texte.contains("Repas du 12"), "bloc du 12 réinséré");
    // L'ordre trié par date est rétabli dans le fichier.
    let mut last = "0000-00-00".to_string();
    for line in texte.lines().filter(|l| l.starts_with("2026-")) {
        assert!(
            &line[..10] >= last.as_str(),
            "ordre trié : {last:?} puis {line:?}"
        );
        last = line[..10].to_string();
    }

    // Cas 2 — changement de MOIS : le retrait (avril) et l'insertion
    // (mai, fichier créé) passent en une mutation pré-vérifiée ensemble.
    let txn = courses("2026-04-28", dec!(30.00), "Courses du 28");
    let snap = append_transaction(&apres, &txn).expect("append avril 28");
    let index = index_of(&snap, "2026-04-28".parse().unwrap()).expect("index du 28");
    let final_ = replace_transaction(
        &snap,
        index,
        &courses("2026-05-02", dec!(30.00), "Courses du 02"),
    )
    .expect("replace inter-mois");
    assert!(final_.is_valid(), "{:?}", final_.errors());

    let avril = common::monthly(&main, 2026, 4);
    assert!(
        !avril.contains("Courses du 28"),
        "retrait du fichier d'avril"
    );
    let mai = common::monthly(&main, 2026, 5);
    assert!(
        mai.contains("# Transactions 2026-05"),
        "fichier de mai créé (avec en-tête)"
    );
    assert!(mai.contains("Courses du 02"), "bloc réinséré dans mai");

    // Soldes : CC a suivi — l'assertion `balance` du 2026-04-01
    // reste intacte, et à fin de ledger :
    // 6877.39 (contrôle 04-01) − 12 (Repas du 12) − 30 (Courses du 02, dans
    // un « Courses » la banque est créditée −30 où qu'aillent la date).
    let cc = final_
        .balance_of(
            "Assets:Banque:CompteCourant",
            "2026-05-02".parse().unwrap(),
            Through::EndOfDay,
        )
        .expect("soldes");
    assert_eq!(cc.and_then(|m| m.get("EUR").copied()), Some(dec!(6835.39)));

    common::cleanup(&scratch);
}

#[test]
fn append_transactions_est_tout_ou_rien() {
    // spec: importer-releve/Écriture par le chemin standard/Ligne refusée par la pré-vérification
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();
    let base = Snapshot::load(&main).expect("copie valide");

    // Troisième ligne déséquilibrée : tout le lot doit être refusé, y compris
    // les deux lignes valides des mois précédents. Avril et mai 2026 sont
    // couverts par les globs de `main.beancount` (donc réellement validés) et
    // leurs fichiers mensuels n'existent pas encore.
    let mut invalide = courses("2026-05-10", dec!(20.00), "Ligne refusée");
    if let Some(posting) = invalide.postings.first_mut()
        && let Some(rustledger_core::IncompleteAmount::Complete(units)) = posting.units.as_mut()
    {
        units.number = dec!(19.00);
    }

    let lot = [
        courses("2026-04-10", dec!(10.00), "Relevé — avril"),
        courses("2026-05-10", dec!(20.00), "Relevé — mai"),
        invalide,
    ];
    assert!(
        append_transactions(&base, &lot).is_err(),
        "une ligne invalide refuse tout le lot"
    );
    for mois in [4, 5] {
        let fichier = monthly_file(&main, format!("2026-{mois:02}-01").parse().unwrap());
        assert!(
            !fichier.exists(),
            "aucune écriture partielle : {} ne doit pas exister",
            fichier.display()
        );
    }

    common::cleanup(&scratch);
}

#[test]
fn append_transactions_ecrit_plusieurs_mois_tries() {
    // spec: garantir-integrite-ecritures/Écriture canonique et chirurgicale/Fichier mensuel inexistant
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();
    let base = Snapshot::load(&main).expect("copie valide");

    // Ordre d'arrivée volontairement non chronologique.
    let lot = [
        courses("2026-04-20", dec!(5.00), "Relevé — 20 avril"),
        courses("2026-05-03", dec!(7.00), "Relevé — 3 mai"),
        courses("2026-04-05", dec!(10.00), "Relevé — 5 avril"),
    ];
    let apres = append_transactions(&base, &lot).expect("lot valide");
    assert!(apres.is_valid(), "{:?}", apres.errors());

    let avril = common::monthly(&main, 2026, 4);
    assert!(avril.contains("Relevé — 5 avril"));
    assert!(avril.contains("Relevé — 20 avril"));
    assert!(
        avril.find("Relevé — 5 avril") < avril.find("Relevé — 20 avril"),
        "blocs triés par date malgré l'ordre d'arrivée"
    );
    assert_eq!(
        avril.matches("# Transactions 2026-04").count(),
        1,
        "un seul en-tête pour plusieurs transactions du même mois"
    );

    let mai = common::monthly(&main, 2026, 5);
    assert!(mai.contains("# Transactions 2026-05"));
    assert!(mai.contains("Relevé — 3 mai"));

    common::cleanup(&scratch);
}

#[test]
fn append_annee_non_incluse_ajoute_include_et_relit() {
    // spec: garantir-integrite-ecritures/Écriture canonique et chirurgicale/Année non incluse
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();
    let base = Snapshot::load(&main).expect("copie valide");
    let avant = std::fs::read_to_string(&main).expect("main lisible");

    // 2027 n'est couvert par aucun glob : sans include, le fichier mensuel
    // serait écrit mais jamais chargé (transaction invisible).
    let txn = courses("2027-01-05", dec!(9.00), "Janvier 2027");
    let apres = append_transaction(&base, &txn).expect("écriture hors globs acceptée");

    let texte = std::fs::read_to_string(&main).expect("main après écriture");
    assert_ne!(texte, avant, "main.beancount modifié");
    assert!(
        texte.contains("include \"transactions/2027/*.beancount\""),
        "include de l'année ajouté : {texte}"
    );
    assert!(
        texte.contains("include \"transactions/2026/*.beancount\""),
        "includes existants conservés : {texte}"
    );
    assert!(
        texte.find("transactions/2026/*").expect("2026")
            < texte.find("transactions/2027/*").expect("2027"),
        "includes triés par année : {texte}"
    );

    // La transaction est bien relue : c'était le bug (fichier jamais chargé).
    assert!(
        apres
            .transactions()
            .iter()
            .filter_map(|index| apres.transaction(*index))
            .any(|t| t.narration.as_str() == "Janvier 2027"),
        "transaction relue dans le snapshot"
    );
    assert!(common::monthly(&main, 2027, 1).contains("Janvier 2027"));

    // Second appel dans la même année : l'include n'est pas dupliqué.
    let seconde = append_transaction(&apres, &courses("2027-02-05", dec!(3.00), "Février 2027"))
        .expect("second appel");
    let texte = std::fs::read_to_string(&main).expect("main après second appel");
    assert_eq!(
        texte.matches("transactions/2027/*.beancount").count(),
        1,
        "un seul include : {texte}"
    );
    assert!(seconde.is_valid(), "{:?}", seconde.errors());

    common::cleanup(&scratch);
}

#[test]
fn replace_vers_annee_non_incluse_ajoute_include() {
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();
    let base = Snapshot::load(&main).expect("copie valide");

    let txn = courses("2026-04-20", dec!(12.00), "Repas d'avril");
    let snap = append_transaction(&base, &txn).expect("append avril");
    let index = index_of(&snap, "2026-04-20".parse().unwrap()).expect("index du repas");
    let apres = replace_transaction(
        &snap,
        index,
        &courses("2027-01-20", dec!(12.00), "Repas de janvier 2027"),
    )
    .expect("replace vers 2027");

    let texte = std::fs::read_to_string(&main).expect("main lisible");
    assert!(
        texte.contains("include \"transactions/2027/*.beancount\""),
        "include de la nouvelle année : {texte}"
    );
    assert!(common::monthly(&main, 2027, 1).contains("Repas de janvier 2027"));
    assert!(!common::monthly(&main, 2026, 4).contains("Repas d'avril"));
    assert!(apres.is_valid(), "{:?}", apres.errors());

    common::cleanup(&scratch);
}

#[test]
fn replace_transaction_dans_main_vers_annee_non_incluse_sans_doublon() {
    // spec: garantir-integrite-ecritures/Atomicité et revalidation/Deux patches sur le même fichier
    // Régression : la transaction vit dans `main.beancount` et change d'année.
    // Le retrait et l'ajout de l'include visent alors le MÊME fichier ; sans
    // fusion des patches, le second (calculé sur le contenu disque) écrasait
    // le premier et l'ancienne transaction restait, en double avec la nouvelle.
    let root = common::scratch_vide();
    let main = root.join("main.beancount");
    std::fs::write(
        &main,
        concat!(
            "option \"operating_currency\" \"EUR\"\n\n",
            "2026-01-01 open Assets:Banque:CompteCourant\n",
            "2026-01-01 open Expenses:Alimentation:Restaurants\n\n",
            "2026-04-10 * \"Ancienne transaction\"\n",
            "  Expenses:Alimentation:Restaurants   10.00 EUR\n",
            "  Assets:Banque:CompteCourant        -10.00 EUR\n",
        ),
    )
    .expect("ledger de test");
    let base = Snapshot::load(&main).expect("chargement");
    let index = index_of(&base, "2026-04-10".parse().expect("date")).expect("index de l'ancienne");

    let apres = replace_transaction(
        &base,
        index,
        &courses("2027-01-20", dec!(10.00), "Nouvelle transaction"),
    )
    .expect("remplacement vers une année non incluse");
    assert!(apres.is_valid(), "{:?}", apres.errors());

    let texte = std::fs::read_to_string(&main).expect("main lisible");
    assert!(
        !texte.contains("Ancienne transaction"),
        "l'ancienne transaction a disparu de main.beancount : {texte}"
    );
    assert_eq!(
        texte
            .matches("include \"transactions/2027/*.beancount\"")
            .count(),
        1,
        "l'include de la nouvelle année est ajouté une seule fois : {texte}"
    );
    assert!(
        common::monthly(&main, 2027, 1).contains("Nouvelle transaction"),
        "la nouvelle transaction est écrite dans son fichier mensuel"
    );
    let occurrences = apres
        .entries()
        .iter()
        .filter(|e| {
            matches!(
                e.value,
                rustledger_core::Directive::Transaction(ref t)
                    if t.narration.as_str() == "Nouvelle transaction"
            )
        })
        .count();
    assert_eq!(
        occurrences, 1,
        "la nouvelle transaction figure une seule fois"
    );

    common::cleanup(&root);
}

#[test]
fn espacement_canonique_apres_insertions() {
    // spec: garantir-integrite-ecritures/Écriture canonique et chirurgicale/Espacement canonique
    let root = common::scratch_vide();
    let main = root.join("main.beancount");
    std::fs::write(
        &main,
        concat!(
            "option \"operating_currency\" \"EUR\"\n\n",
            "2026-01-01 open Assets:Banque:CompteCourant\n",
            "2026-01-01 open Expenses:Alimentation:Restaurants\n",
        ),
    )
    .expect("ledger de test");

    let mut snap = Snapshot::load(&main).expect("chargement");
    for (jour, libelle) in [
        ("2026-04-05", "Première"),
        ("2026-04-10", "Deuxième"),
        ("2026-04-15", "Troisième"),
    ] {
        snap = append_transaction(&snap, &courses(jour, dec!(5.00), libelle)).expect("ajout");
    }

    let texte = common::monthly(&main, 2026, 4);
    assert!(
        !texte.contains("\n\n\n"),
        "jamais deux lignes vides de suite : {texte:?}"
    );
    assert!(
        texte.ends_with("EUR\n"),
        "un seul saut de ligne final : {texte:?}"
    );
    let corps = texte
        .strip_suffix('\n')
        .expect("un seul saut de ligne final");
    let blocs: Vec<&str> = corps.split("\n\n").collect();
    assert_eq!(blocs.len(), 4, "en-tête + trois blocs : {texte:?}");
    assert!(
        blocs[0].starts_with("# Transactions 2026-04"),
        "{:?}",
        blocs[0]
    );
    for bloc in &blocs[1..] {
        assert!(bloc.starts_with("2026-"), "bloc à sa place : {bloc:?}");
        assert!(!bloc.ends_with('\n'), "pas de saut parasite : {bloc:?}");
    }

    common::cleanup(&root);
}

#[test]
fn append_ledger_neuf_chemin_relatif() {
    // spec: garantir-integrite-ecritures/Pré-vérification sur copie scratch/Ledger neuf ouvert par un chemin relatif
    // Régression : seul un `main.beancount` **relatif** sans répertoire
    // `transactions/` reproduit le refus « cible hors ledger » (les ancêtres
    // existants étaient canonisables, le chemin nu ne l'était pas).
    static VERROU: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _garde = VERROU.lock().unwrap_or_else(|e| e.into_inner());

    let root = common::scratch_vide();
    std::fs::write(
        root.join("main.beancount"),
        concat!(
            "option \"operating_currency\" \"EUR\"\n\n",
            "2026-01-01 open Assets:Banque:CompteCourant\n",
            "2026-01-01 open Expenses:Alimentation:Restaurants\n",
        ),
    )
    .expect("ledger neuf");

    let ancien = std::env::current_dir().expect("répertoire courant");
    let restaure = RepertoireCourant(ancien);
    std::env::set_current_dir(&root).expect("passage dans le ledger");

    let base = Snapshot::load(std::path::Path::new("main.beancount"))
        .expect("chargement par chemin relatif");
    let apres = append_transaction(&base, &courses("2026-03-26", dec!(5.00), "Chemin relatif"))
        .expect("écriture acceptée sur un chemin relatif");

    assert!(
        root.join("transactions/2026/03.beancount").exists(),
        "le fichier mensuel est créé sous la racine du ledger"
    );
    assert!(
        apres
            .entries()
            .iter()
            .any(|e| matches!(e.value, rustledger_core::Directive::Transaction(ref t) if t.narration.as_str() == "Chemin relatif")),
        "la transaction figure dans le snapshot rechargé"
    );

    drop(restaure);
    common::cleanup(&root);
}

/// Index (dans l'ordre des entrées) de la première transaction datée `date`.
fn index_of(snapshot: &Snapshot, date: NaiveDate) -> Option<usize> {
    snapshot
        .entries()
        .iter()
        .enumerate()
        .find(|(_, e)| {
            matches!(
                e.value,
                rustledger_core::Directive::Transaction(ref t) if t.date == date
            )
        })
        .map(|(i, _)| i)
}

#[test]
fn suppression_preserve_commentaires_et_autres_blocs() {
    // spec: garantir-integrite-ecritures/Suppression par span/Suppression
    // Régression : le span parseur d'une directive s'étend jusqu'à la
    // suivante (commentaires de queue compris) et l'édition ne doit ni
    // perdre le texte AVANT le bloc, ni les commentaires APRÈS lui.
    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();

    let file = monthly_file(&main, "2026-04-01".parse().unwrap());
    std::fs::create_dir_all(file.parent().unwrap()).expect("répertoire avril");
    std::fs::write(
        &file,
        concat!(
            "# Transactions 2026-04 — test.\n",
            "\n",
            "2026-04-05 * \"Courses A\"\n",
            "  Expenses:Alimentation:Restaurants   10.00 EUR\n",
            "  Assets:Banque:CompteCourant        -10.00 EUR\n",
            "\n",
            "# entre les deux\n",
            "\n",
            "2026-04-10 * \"Courses B\"\n",
            "  Expenses:Alimentation:Restaurants    5.00 EUR\n",
            "  Assets:Banque:CompteCourant         -5.00 EUR\n",
            "\n",
        ),
    )
    .expect("fabrication du fichier");

    let snapshot = Snapshot::load(&main).expect("ledger avec fichier fabriqué");
    let index = index_of(&snapshot, "2026-04-10".parse().unwrap()).expect("index de B");
    let after = remove_transaction(&snapshot, index).expect("suppression B");
    assert!(after.is_valid(), "{:?}", after.errors());

    let text = std::fs::read_to_string(&file).expect("relecture");
    assert!(text.contains("# Transactions 2026-04"), "en-tête intact");
    assert!(text.contains("Courses A"), "bloc précédent intact");
    assert!(text.contains("# entre les deux"), "commentaire intact");
    assert!(!text.contains("Courses B"), "bloc supprimé");

    common::cleanup(&scratch);
}

#[test]
fn warning_preexistant_ne_bloque_pas_l_ecriture() {
    // spec: garantir-integrite-ecritures/Pré-vérification sur copie scratch/Warning préexistant
    // Un ledger avec un warning (compte fermé non soldé) doit rester
    // inscriptible : la revalidation post-écriture ne doit pas le compter
    // comme une erreur fatale (sinon le fichier est écrit puis l'API renvoie
    // un échec, et un second envoi duplique la transaction).
    let root = common::scratch_vide();
    let main = root.join("main.beancount");
    std::fs::write(
        &main,
        concat!(
            "option \"operating_currency\" \"EUR\"\n\n",
            "2026-01-01 open Assets:CC\n",
            "2026-01-01 open Expenses:X\n\n",
            "2026-01-10 * \"courses\"\n",
            "  Expenses:X  10.00 EUR\n",
            "  Assets:CC  -10.00 EUR\n\n",
            "2026-02-01 close Assets:CC\n",
        ),
    )
    .expect("écriture du ledger de test");

    let base = Snapshot::load(&main).expect("ledger chargé");
    assert!(
        !base.errors().is_empty(),
        "le compte fermé non soldé doit produire un diagnostic"
    );
    assert!(
        base.is_valid(),
        "un warning ne rend pas le ledger invalide : {:?}",
        base.errors()
    );

    let txn = Transaction::new("2026-01-20".parse().expect("date ISO"), "Après warning")
        .with_flag('*')
        .with_synthesized_posting(Posting::new("Expenses:X", Amount::new(dec!(12.00), "EUR")))
        .with_synthesized_posting(Posting::new("Assets:CC", Amount::new(dec!(-12.00), "EUR")));
    let apres = append_transaction(&base, &txn).expect("écriture acceptée malgré le warning");
    assert!(apres.is_valid(), "{:?}", apres.errors());
    assert!(!apres.errors().is_empty(), "le warning est préservé");

    let relu = Snapshot::load(&main).expect("rechargement");
    assert!(relu.is_valid());
    assert!(
        common::monthly(&main, 2026, 1).contains("Après warning"),
        "la transaction écrite figure dans le fichier mensuel"
    );
    common::cleanup(&root);
}

/// Ledger minimal : deux comptes ouverts, aucune assertion.
const OUVERTURES: &str = concat!(
    "2026-01-01 open Assets:CC\n",
    "2026-01-01 open Expenses:X\n",
    "2026-01-01 open Assets:Banque:CompteCourant\n",
    "2026-01-01 open Expenses:Alimentation:Restaurants\n",
);

#[test]
fn span_perimee_refusee() {
    // spec: garantir-integrite-ecritures/Suppression par span/Fichier modifié depuis le chargement
    let root = common::scratch_vide();
    let main = root.join("main.beancount");
    std::fs::write(
        &main,
        format!(
            "option \"operating_currency\" \"EUR\"\n\n{OUVERTURES}\n\
             2026-04-10 * \"A\"\n  Expenses:X  10.00 EUR\n  Assets:CC  -10.00 EUR\n\n\
             2026-04-20 * \"B\"\n  Expenses:X  5.00 EUR\n  Assets:CC  -5.00 EUR\n"
        ),
    )
    .expect("ledger de test");
    let base = Snapshot::load(&main).expect("chargement");
    let index = index_of(&base, "2026-04-20".parse().expect("date")).expect("index de B");

    // Édition externe : deux commentaires en tête décalent tous les offsets.
    let contenu = std::fs::read_to_string(&main).expect("lecture");
    let modifie = format!("# note externe 1\n# note externe 2\n{contenu}");
    std::fs::write(&main, &modifie).expect("édition externe");

    let erreur = remove_transaction(&base, index).expect_err("suppression refusée");
    assert!(
        erreur.to_string().contains("rechargez"),
        "message explicite : {erreur}"
    );
    assert_eq!(
        std::fs::read_to_string(&main).expect("relecture"),
        modifie,
        "le fichier n'a pas été touché"
    );

    common::cleanup(&root);
}

#[test]
fn suppression_derniere_transaction_fichier_vide() {
    // spec: garantir-integrite-ecritures/Suppression par span/Dernière transaction d'un fichier
    let root = common::scratch_vide();
    let main = root.join("main.beancount");
    let mensuel = root.join("transactions/2026/01.beancount");
    std::fs::create_dir_all(mensuel.parent().expect("répertoire")).expect("arborescence");
    std::fs::write(
        &mensuel,
        "2026-01-10 * \"Seule\"\n  Expenses:X  7.00 EUR\n  Assets:CC  -7.00 EUR\n",
    )
    .expect("fichier mensuel");
    std::fs::write(
        &main,
        format!(
            "option \"operating_currency\" \"EUR\"\n\ninclude \"transactions/2026/01.beancount\"\n\n{OUVERTURES}"
        ),
    )
    .expect("main");

    let base = Snapshot::load(&main).expect("chargement");
    let index = index_of(&base, "2026-01-10".parse().expect("date")).expect("index");
    let apres = remove_transaction(&base, index).expect("suppression acceptée");

    assert!(apres.is_valid(), "{:?}", apres.errors());
    assert!(apres.transactions().is_empty(), "plus aucune transaction");
    assert!(mensuel.exists(), "le fichier reste présent");
    assert_eq!(
        std::fs::read_to_string(&mensuel).expect("relecture").trim(),
        "",
        "fichier vide, jamais supprimé"
    );

    common::cleanup(&root);
}

#[cfg(unix)]
#[test]
fn ecriture_groupee_permission_refusee() {
    // spec: garantir-integrite-ecritures/Atomicité et revalidation/Fichier refusé en cours de mutation
    use std::os::unix::fs::PermissionsExt;

    let main = ledger_copy();
    let scratch = main.parent().unwrap().parent().unwrap().to_path_buf();
    let base = Snapshot::load(&main).expect("copie valide");
    let snap = append_transaction(&base, &courses("2026-04-20", dec!(12.00), "À déplacer"))
        .expect("append");
    let index = index_of(&snap, "2026-04-20".parse().expect("date")).expect("index");

    let annee = main.parent().unwrap().join("transactions/2027");
    std::fs::create_dir_all(&annee).expect("répertoire cible");
    let mut permissions = std::fs::metadata(&annee).expect("metadata").permissions();
    permissions.set_mode(0o555);
    std::fs::set_permissions(&annee, permissions).expect("lecture seule");

    // Sous root (CI conteneurisée), 0555 n'empêche rien : le test n'a pas d'objet.
    if std::fs::write(annee.join("sonde"), b"x").is_ok() {
        let _ = std::fs::remove_file(annee.join("sonde"));
        let mut permissions = std::fs::metadata(&annee).expect("metadata").permissions();
        permissions.set_mode(0o755);
        let _ = std::fs::set_permissions(&annee, permissions);
        eprintln!("permissions non bloquantes (root ?) — test ignoré");
        common::cleanup(&scratch);
        return;
    }

    let resultat = replace_transaction(
        &snap,
        index,
        &courses("2027-01-10", dec!(12.00), "À déplacer"),
    );
    assert!(
        resultat.is_err(),
        "l'écriture doit être refusée : {resultat:?}"
    );

    let avril = common::monthly(&main, 2026, 4);
    assert!(
        avril.contains("À déplacer"),
        "le fichier d'origine reste intact : {avril}"
    );
    assert!(
        !annee.join("01.beancount").exists(),
        "aucun fichier partiel créé dans l'année refusée"
    );

    let mut permissions = std::fs::metadata(&annee).expect("metadata").permissions();
    permissions.set_mode(0o755);
    std::fs::set_permissions(&annee, permissions).expect("permissions rétablies");
    common::cleanup(&scratch);
}

#[test]
fn erreur_fatale_preexistante_ne_bloque_pas() {
    // spec: garantir-integrite-ecritures/Pré-vérification sur copie scratch/Erreur fatale préexistante
    let root = common::scratch_vide();
    let main = root.join("main.beancount");
    std::fs::write(
        &main,
        format!(
            "option \"operating_currency\" \"EUR\"\n\n{OUVERTURES}\n\
             2026-01-10 * \"Amorce\"\n  Expenses:X  10.00 EUR\n  Assets:CC  -10.00 EUR\n\n\
             2026-02-01 balance Assets:CC 999.00 EUR\n"
        ),
    )
    .expect("ledger de test");
    let base = Snapshot::load(&main).expect("le ledger se charge");
    assert!(
        !base.is_valid(),
        "l'assertion fausse doit rendre le ledger invalide"
    );

    let txn = courses("2026-01-20", dec!(12.00), "Après erreur préexistante");
    let apres =
        append_transaction(&base, &txn).expect("écriture acceptée malgré l'erreur préexistante");
    assert!(
        apres
            .transactions()
            .iter()
            .filter_map(|i| apres.transaction(*i))
            .any(|t| t.narration.as_str() == "Après erreur préexistante"),
        "la transaction figure dans le snapshot rechargé"
    );

    common::cleanup(&root);
}

#[test]
fn include_annee_formate_differemment() {
    // spec: garantir-integrite-ecritures/Écriture canonique et chirurgicale/Include d'année formaté différemment
    let root = common::scratch_vide();
    let main = root.join("main.beancount");
    let mars = root.join("transactions/2026/03.beancount");
    std::fs::create_dir_all(mars.parent().expect("répertoire")).expect("arborescence");
    std::fs::write(
        &mars,
        "2026-03-10 * \"Mars\"\n  Expenses:X  3.00 EUR\n  Assets:CC  -3.00 EUR\n",
    )
    .expect("mars");
    std::fs::write(
        &main,
        format!(
            "option \"operating_currency\" \"EUR\"\ninclude  \"transactions/2026/*.beancount\"  ; années\n\n{OUVERTURES}"
        ),
    )
    .expect("main");
    let base = Snapshot::load(&main).expect("chargement");
    let avant = std::fs::read_to_string(&main).expect("lecture");

    let apres = append_transaction(&base, &courses("2026-04-10", dec!(9.00), "Avril formaté"))
        .expect("l'include formaté différemment est reconnu");

    assert!(apres.is_valid(), "{:?}", apres.errors());
    assert_eq!(
        std::fs::read_to_string(&main).expect("relecture"),
        avant,
        "aucun include dupliqué"
    );
    assert!(
        apres
            .transactions()
            .iter()
            .filter_map(|i| apres.transaction(*i))
            .any(|t| t.narration.as_str() == "Avril formaté"),
        "la transaction est relue"
    );

    common::cleanup(&root);
}

#[test]
fn include_mensuel_explicite() {
    // spec: garantir-integrite-ecritures/Écriture canonique et chirurgicale/Include mensuel explicite
    let root = common::scratch_vide();
    let main = root.join("main.beancount");
    let janvier = root.join("transactions/2026/01.beancount");
    std::fs::create_dir_all(janvier.parent().expect("répertoire")).expect("arborescence");
    std::fs::write(
        &janvier,
        "2026-01-10 * \"Janvier\"\n  Expenses:X  4.00 EUR\n  Assets:CC  -4.00 EUR\n",
    )
    .expect("janvier");
    std::fs::write(
        &main,
        format!(
            "option \"operating_currency\" \"EUR\"\ninclude \"transactions/2026/01.beancount\"\n\n{OUVERTURES}"
        ),
    )
    .expect("main");
    let base = Snapshot::load(&main).expect("chargement");

    let apres = append_transaction(
        &base,
        &courses("2026-02-05", dec!(6.00), "Février explicite"),
    )
    .expect("écriture dans un mois non couvert");

    let texte = std::fs::read_to_string(&main).expect("main");
    assert!(
        texte.contains("include \"transactions/2026/02.beancount\""),
        "include du mois cible ajouté : {texte}"
    );
    assert!(
        !texte.contains("transactions/2026/*.beancount"),
        "pas de glob qui chargerait janvier deux fois : {texte}"
    );
    assert_eq!(
        apres
            .transactions()
            .iter()
            .filter_map(|i| apres.transaction(*i))
            .filter(|t| t.narration.as_str() == "Février explicite")
            .count(),
        1,
        "transaction relue une seule fois"
    );

    common::cleanup(&root);
}
