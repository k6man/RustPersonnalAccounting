# rustledger 0.25.0 — notes techniques

Référence issue de la reconnaissance du 2026-10-29, des écarts découverts pendant les jalons 2 à 7,
puis de la montée en 0.25.0 du 2026-12-06 (extraite de l'ancien `TODO.md`). **Source de vérité : les
sources publiées** (`~/.cargo/registry/src/…/rustledger-*-0.25.0/`), pas la documentation du dépôt
`main`. À revoir si l'épinglage `=0.25.0` est un jour déplacé (voir ADR-001) ; ne pas faire de
`cargo update` sans lecture du CHANGELOG, avec les tests golden en garde-fou.

Vérifié le 2026-12-06 : compilation, `cargo test --workspace`, `clippy -D warnings` et
`rledger check examples/ledger/main.beancount` verts avec les bibliothèques 0.25.0, `jiff 1.1.0` et
le CLI `rledger 0.25.0` ; `rledger extract` rejoué sur le profil d'exemple `generic-euro-csv`.

## Capacités vérifiées (0.25.0, publié le 2026-12-06)

- Crates : `rustledger-{core,parser,loader,booking,validate,query,plugin,budget,returns,ops,importer,completion,lsp,wasm}`
  et le CLI `rledger` (`check`, `query`, `format`, `report budget`, `extract`…).
- `custom` : `Directive::Custom(Custom { date, custom_type, values: Vec<MetaValue>, meta })` ; la
  sérialisation est préservée (`format_custom_lines`, `format_directives`).
- `rustledger-budget` : modèle Fava complet (`read_budget`, `Budgets::from_directives`, `accrue`,
  `compare(directives, types, from, to, children, filter) -> Comparison`) ; accrual par jour au
  dénominateur calendaire exact, supersession par `(account, currency)`, ancrage calendaire, agrégation
  hiérarchique (`covers`), non-rétroactivité. **Le rollover n'est pas fourni** : il est calculé dans
  `rpa-budget`.
- Loader : `load(path, &LoadOptions) -> Ledger` = includes + plugins (33 natifs) + booking (7 méthodes)
  + validation ; `Ledger { directives: Vec<Spanned<Directive>>, options, errors, source_map,
  display_context, booking_method, … }`, `balance_view()` pour la vue comptable des pads,
  `canonical_sort_key`.
- `Ledger::booking_method` (public depuis 0.25) : la méthode **effective** — l'option du fichier,
  sinon celle des `LoadOptions`. C'est elle que rejoue `Snapshot::balances_at`.
- Types : `Decimal = rust_decimal`, `NaiveDate = jiff::civil::Date` avec **jiff 1.x** (chrono écarté).
- BQL : `rustledger-query` est disponible, mais les rapports maison itèrent `Ledger.directives`.
- MSRV : rustc 1.97 (workspace épinglé 1.98). Licence : GPL-3.0-only (option commerciale en parallèle).

## jiff 1.x — contrainte imposée par la 0.25

`rustledger-core`, `-budget` et `-loader` 0.25 dépendent de **jiff 1.0** ; le workspace suit
(`jiff = "1"`). Rester en 0.2 met deux jiff dans l'arbre : `NaiveDate` (jiff 1) n'est plus le même
type que notre `jiff::Span`, et `Date::checked_add(shift)` ne compile plus (duplication d'année).

- `jiff::Zoned` → **`jiff::ZonedDateTime`** (`now()`, `date()`, `strftime()` inchangés).
- `Timestamp::to_zoned(tz)` → **`to_zoned_datetime(tz)`** (infaillible, `TimeZone` en argument).
- `Span::new().years(n)` inchangé ; une fois le workspace en jiff 1, `checked_add(span)` fonctionne.

## Écarts d'API : 0.25.0 publiée vs dépôt `main`

- `BookingEngine` n'a **pas** `for_ledger` ni `into_presented_inventories` : utiliser `with_method` +
  `register_account_methods(view.iter())` + `apply(txn)` + `into_inventories()`. La présentation et
  l'arrondi relèvent de l'affichage.
- `Span` a des **champs privés** : lire `span.start()` / `span.end()` (en `usize`), construire avec
  `Span::new(start, end)` (panique au-delà de 4 Gio) ou `Span::try_new`. Aucun `span.start` direct.
- `Transaction` : `tags`, `links` et `trailing_comments` sont des **méthodes** (`tags()`, `links()`,
  `trailing_comments()`), les données vivent dans `Transaction::extras` (`TransactionExtras`).
  Écrire avec `set_tags`/`set_links`/`set_trailing_comments` ou `*_mut()` ; plus d'affectation de champ.
- `Posting::comments` est un `PostingComments` (listes `leading()` / `trailing()`) ;
  `Posting::trailing_comments` n'existe plus.
- `Balance::tolerance` est privée : `tolerance()`, `set_tolerance`, `with_tolerance`, et
  `Balance::new(date, account, amount)` (+ `with_meta`) au lieu d'un littéral de struct.
- `Open::booking` est un `Option<InternedStr>` : `as_deref()`, `with_booking(impl Into<InternedStr>)`.
- `Open.meta` reste `Metadata` = `FxHashMap<String, MetaValue>` (lecture via `meta.get("ceiling")`) ;
  `MetaMap` du dépôt `main` n'est pas ré-exporté.
- `Spanned` se prend dans `rustledger_core` (ré-export, même type que celui du loader, dont le
  ré-export est privé).
- `ErrorLocation { file, line, column }` (`column`, pas `col`) ; `LedgerError` n'a **pas** de champ
  `hint` ; `errors: Vec<LedgerError>`. `LedgerError::is_booking_failure` (nouveau) distingue un refus
  de booking d'un constat du validateur qui porterait le même code E4xxx.
- Les vues de soldes prennent un `rustledger_booking::Padding` (et non un multiplicateur de
  tolérance) ; `rpa-core` ne les appelle pas directement : `Ledger::balance_view()` porte déjà le bon
  padding.
- `rust_decimal_macros` : pas de 1.43 publiée, **1.40** épinglée (dev-dependency).
- git2 0.21 : `StatusEntry::path()` renvoie un `Result` ; `Commit::summary()` renvoie
  `Result<Option<&str>>` (`ok().flatten()`) ; `DiffOptions::include_untracked(true)` est indispensable pour
  que `resume_diff` voie les nouveaux fichiers non suivis.

## Pièges de comportement

- **Ligne `#` seule = erreur de parse depuis 0.25** (`P0012 unexpected input`). Écrire `# ` (avec
  l'espace), `# texte`, `;` ou une ligne vide. C'est ce qui avait cassé la CI, et c'est la raison
  pour laquelle le CLI `rledger` est épinglé sur la même version que les bibliothèques.
- **Ordre des diagnostics** : depuis 0.25, `rledger check` liste ses constats dans l'ordre de
  bean-check (par passe : booking, documents, plugins, pad, balance, open/close, comptes inconnus…),
  et non plus par phase puis par date. À garder en tête si une sortie de `rpa check` paraît
  réordonnée.
- **Fichier de ledger absent** : toutes les commandes du CLI sortent en **2** (`query`, `report`,
  `doctor`, `price`), comme `check` et `format` ; un script qui testait 1 doit tester 2.
- **Chemins de la `SourceMap`** : tels qu'inclus (relatifs possibles) **ou canoniques** (macOS : `/var`
  stocké en `/private/var`). Toute comparaison de chemins se fait après canonisation des deux côtés
  (`Snapshot::resolve_source`, `canonize` dans le writer), sinon `strip_prefix` échoue ou un même fichier
  passe pour deux fichiers distincts.
- **Span d'une directive** : elle s'étend du début de la directive au début de la **suivante** (parité
  beancount) et avale lignes vides et commentaires de queue. Toute édition chirurgicale recale le bloc
  logique avec `rpa_core::writer::split_directive_block` (première ligne + lignes indentées non
  commentaires).
- **Équilibre** : beancount équilibre **par groupe de devise** ; une transaction −100 EUR / +90 USD sans
  annotation de prix n'est pas équilibrée. La validation de forme du brouillon suit cette sémantique.
- **Assertions `balance`** : vérifiées à 00:00 de leur date (voir ADR-005).
- **`rledger extract` et `amount_locale`** : la locale fixe les **séparateurs**, pas seulement le
  format d'affichage. `fr_FR` lit `-45.67` comme **-4567** (le point est un séparateur de milliers) et
  attend la virgule décimale ; un export à point décimal veut `en_US`. Vérifié sur 0.25.0 :
  `rledger extract --config … --importer <nom>` applique la locale du profil. `--profile` ne sélectionne
  que par `filename_pattern`, d'où `--importer` dans `rpa-core::importer`.
- **Clés de profil** : une seule clé inconnue fait refuser tout le fichier (`unknown field
  description_column, expected one of …`). La colonne libellé est `narration_column` ; les options
  valides sont celles listées dans le message d'erreur de `rledger`. `skip_header` attend un booléen
  TOML (`Option<bool>`), pas une chaîne.
- **Contrepartie de `extract`** : la sortie réelle écrit un posting sans montant
  (`Expenses:Unknown`), que beancount équilibre avec la ligne précédente — comportement inchangé en
  0.25, couvert par `import_gui`.
- `Bucket::label` produit un libellé de ligne de total (« TOTAL », « TOTAL (Assets) ») ; pour un nom de
  catégorie, utiliser `AccountTypeKind::as_str()` (vocabulaire filaire).
- **Budget mensuel Fava** : en force tous les mois suivants jusqu'à supersession (décembre est budgété
  même sans écriture) ; le réel ne compte qu'à partir du début d'effet.
- `compare` n'invente pas de ligne sans directive : les budgets du ledger sont posés sur les **feuilles**.
  L'arbre des préfixes de l'éditeur est synthétisé ; l'agrégat est la somme des lignes **de tête**
  (jamais re-sommée sous un ancêtre déjà budgété).
- `Close { date, account }` joint aux `Open` donne les bornes d'existence par compte (base de
  l'autocomplétion « comptes ouverts à la date »).
- `Repository::discover` marche depuis n'importe quel chemin englobé (fichier du ledger compris). Un commit
  via libgit2 n'exécute **pas** le hook pre-commit (voir ADR-002). Les chemins du statut sont relatifs à la
  racine du dépôt.

## Outillage

- `rledger` exige un `default.file` : `.rledger.toml` à la racine pointe sur le ledger d'exemple pour que
  `rledger report budget` marche sans argument.
- Le cache binaire de rledger (`.main.beancount.cache`) est ignoré (`*.cache`) ; le CLI l'invalide dès qu'un
  fichier source change (format de cache propre à chaque version : la première lecture après montée le
  reconstruit).
- Les tests parallèles d'un même processus partagent l'horloge murale (résolution de l'ordre de la
  microseconde sous macOS) : les scratch de test sont suffixés d'un compteur atomique
  (`tests/common/mod.rs`).
- Le view-model du tableau de bord est recoupé avec `rledger report budget` (le cumul `balances` n'est
  **pas** le réel du mois).
