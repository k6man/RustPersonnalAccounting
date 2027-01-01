# Comptabilité du foyer

[![CI](https://github.com/k6man/RustPersonnalAccounting/actions/workflows/ci.yml/badge.svg)](https://github.com/k6man/RustPersonnalAccounting/actions/workflows/ci.yml)

![Aperçu des écrans](docs/demo-ecrans.gif)

Comptabilité personnelle de foyer (couple + 2 enfants, EUR) fondée sur **Beancount**,
moteur **rustledger** (implémentation Rust), suivi **git** natif, et une interface
terminal **ratatui/crossterm**.

Le ledger Beancount est la seule source de vérité : chaque écriture est un fichier
texte lisible, diffable et validable, que vous gardez chez vous.

## Installation

### Binaires précompilés (recommandé)

Les [releases](https://github.com/k6man/RustPersonnalAccounting/releases/latest)
publient une archive par plateforme, contenant `rpa` (CLI), `rpa-tui` (interface),
la licence, les licences tierces et ce README :

| Plateforme | Archive |
|---|---|
| macOS Apple Silicon | `rpa-<version>-aarch64-apple-darwin.tar.gz` |
| macOS Intel | `rpa-<version>-x86_64-apple-darwin.tar.gz` |
| Linux x86_64 | `rpa-<version>-x86_64-unknown-linux-gnu.tar.gz` |

```sh
tar -xzf rpa-<version>-<plateforme>.tar.gz
sudo install -m 755 rpa-<version>-<plateforme>/rpa \
                     rpa-<version>-<plateforme>/rpa-tui /usr/local/bin/
rpa --version        # ex. « rpa 0.4.0 »
```

Les sommes de contrôle sont dans `SHA256SUMS` (`shasum -a 256 -c SHA256SUMS`).

- **macOS** : les binaires ne sont ni signés ni notarifiés, Gatekeeper bloque donc le
  premier lancement. Après copie : `xattr -d com.apple.quarantine rpa rpa-tui`.
- **Linux** : l'archive est compilée sur une distribution récente ; sur une
  distribution plus ancienne, compilez depuis les sources.

### Via cargo install

```sh
cargo install --git https://github.com/k6man/RustPersonnalAccounting
```

Installe les deux binaires `rpa` et `rpa-tui` dans `~/.cargo/bin/`.
Assurez-vous que `~/.cargo/bin` est dans votre `PATH`.

### Depuis les sources

Prérequis : la toolchain Rust (épinglée par `rust-toolchain.toml`) et `just`.

```sh
cargo build --release   # target/release/rpa (CLI) et target/release/rpa-tui (interface)
just setup              # hooks git du dépôt : validation du ledger avant commit
```

La validation du ledger utilise `rledger` (moteur amont, `brew install rustledger`) ;
à défaut, `rpa check` fait le même travail.

## Lancer

```sh
rpa-tui                                    # ledger désigné par votre configuration
rpa-tui /chemin/vrai/main.beancount        # ledger explicite
rpa check /chemin/vrai/main.beancount      # validation (code 1 si invalide, 2 si usage)
rpa balances /chemin/vrai/main.beancount --date 2026-01-01   # soldes à une date
```

Dans l'interface : **Ctrl+1 à Ctrl+9** (ou **F1..F9**) changent d'écran, **Échap**
revient au tableau de bord, **q** / **Ctrl+C** quittent, **?** affiche l'aide
contextuelle des raccourcis de l'onglet courant. La souris est prise en charge.

## Utiliser avec votre vrai ledger

Le dépôt ne contient **que des données fictives** (`examples/ledger/`) : le vrai
ledger du foyer vit hors de ce dépôt, dans sa propre arborescence (idéalement son
propre dépôt git). Il est désigné par la chaîne de résolution suivante, du plus
précis au plus implicite :

1. **argument** : `rpa-tui /chemin/vrai/main.beancount`
   (ou `target/release/rpa-tui /chemin/vrai/main.beancount` depuis les sources) ;
2. **variable d'environnement** : `RPA_LEDGER=/chemin/vrai/main.beancount` ;
3. **fichier de préférences**, dans `~/.config/RustPersonnalAccounting/config.toml` :

   ```toml
   chemin_ledger = "/chemin/vrai/main.beancount"
   ```

4. **repli** : le ledger d'exemple du dépôt — l'interface affiche alors le badge
   « LEDGER D'EXEMPLE — données fictives ».

Un chemin configuré mais introuvable est signalé clairement **et ne se replie pas
silencieusement sur l'exemple** (pour éviter d'éditer des données fictives en croyant
écrire dans le vrai ledger).

Les réglages de l'application (chemin du ledger, rollover par famille, profil
d'import) vivent dans ce fichier de préférences, jamais dans le ledger. Pour
versionner le vrai ledger avec validation avant chaque commit, `just setup-ledger
<dossier>` (depuis une copie des sources) y attache le hook `pre-commit` du projet.

## Les écrans

### Tableau de bord

Soldes des comptes clés, jauges de plafond à 3 états (normal / ≥ 90 % / dépassement),
patrimoine net (Σ bilan — Equity exclu), budget vs réel du mois courant, courbe du
patrimoine par fin de mois.

![Tableau de bord](docs/screenshots/01-tableau-de-bord.png)

### Journal

Toutes les transactions lisibles, avec **filtres repliables** (`/` pour déployer/replier,
`Esc` pour replier) et pagination ; un clic sélectionne la ligne. La touche **`n`** ouvre un
**overlay de saisie** par-dessus le Journal pour créer ou modifier une transaction sans
changer d'onglet (flag `!` par défaut, compte d'équilibrage pré-rempli depuis la
configuration, tags/liens repliables via `Ctrl+E`). La suppression est confirmée par modale
(Suppr) ; relocalisation par empreinte. Les raccourcis sont affichés en hints clavier
(Entrée: modif · Suppr: suppr · /: filtres · ?: aide).

![Journal](docs/screenshots/02-journal.png)

### Budget

Grille postes × 12 mois avec **arbre hiérarchique repliable** (les groupes sans
directive propre sont synthétisés : agrégat = somme des lignes budgétées de tête,
chaque budget compté une fois), cellules éditables avec confirmation du diff
(modification in place ou supersession datée), duplication d'année N+1 (pour cent ±,
pas d'arrondi), rollover par famille (disponible cumulé ; réglage en TOML local, jamais
dans le ledger).

![Budget](docs/screenshots/04-budget.png)

### Rapports

Dépenses par catégorie × mois (heatmap), comparaison N vs N−1 en barres, revenus,
variation nette d'épargne, taux d'épargne.

![Rapports](docs/screenshots/05-rapports.png)

### Graphiques

Un seul écran à trois mini-onglets — répartition des dépenses en barres horizontales
(bascule année / mois courant, top 8 + agrégat « Autres »), cascade annuelle suivant
l'**identité comptable** Revenus − Dépenses = Δ patrimoine (l'épargne nette, non
additive, est en barre d'information à part — pas de double-compte des intérêts),
budget vs réel du mois en barres groupées.

![Graphiques](docs/screenshots/06-graphiques.png)

### Git

Statut des fichiers modifiés, résumé du diff, message de commit suggéré
(`ledger: AAAA-MM — saisie/édition…`), historique filtré sur le ledger. Le commit
valide le ledger avant d'indexer.

![Git](docs/screenshots/07-git.png)

### Import

Choix du relevé bancaire CSV dans un explorateur intégré (ou saisie du chemin),
conversion en brouillons Beancount éditables selon le profil d'import configuré,
correction du compte de contrepartie, écriture atomique du relevé et de l'include
d'année.

![Import](docs/screenshots/08-import.png)

### Épargne / Allocations

Épargne disponible (Livret A + LDD, hors comptes bloqués), enveloppes d'objectifs avec
part du total alloué, reste non alloué (rouge si négatif) et épargne bloquée (PEE,
assurance vie) présentée à part. Enveloppes lues dans
`allocations_epargnes.beancount` (`custom "allocation" "Nom" montant`, la dernière
valeur datée fait foi) : édition inline avec Entrée, création avec N, suppression avec
confirmation (Suppr). Toute écriture passe par le writer atomique du ledger (copie
scratch + pré-validation + rename) ; si `main.beancount` n'inclut pas encore
`allocations_epargnes.beancount`, l'include est ajouté dans la même écriture.

![Épargne / Allocations](docs/screenshots/09-epargne.png)

### Configuration

Édition des préférences applicatives dans `~/.config/RustPersonnalAccounting/config.toml` :
chemin du vrai ledger, compte d'équilibrage par défaut (validé avant sauvegarde),
profil d'import par défaut, rollover par famille. Accessible via **Ctrl+9** / **F9**,
sauvegarde avec **Ctrl+S**.

## Écrire votre ledger

Tout passe par les writers du projet (copie scratch, pré-validation, écriture
atomique par fichier temporaire + rename, blocs canoniques alignés) : vous n'avez
pas à respecter l'alignement à la main. Quelques conventions, toutes détaillées dans
[`docs/ADR-005-conventions-du-ledger.md`](docs/ADR-005-conventions-du-ledger.md) :

- **Comptes** : noms en français, sans accents dans les identifiants (limite
  Beancount) ; libellés, narrations et interface en français.
  Exemples : `Assets:Banque:CompteCourant`, `Assets:Epargne:LivretA`,
  `Expenses:Alimentation:Courses`, `Expenses:Logement:Loyer`,
  `Income:Salaire:Jeanne`.
- **Montants** : format ledger `"1234.56 EUR"`, alignés par les writers.
- **Plafonds épargne** : métadonnée sur la directive `open`
  (`ceiling: 22950.00 EUR`) — Livret A 22 950 €, LDD 12 000 €.
- **Transactions** : un fichier par mois sous `transactions/AAAA/MM.beancount`,
  inclus par glob depuis `main.beancount` — un fichier mensuel nouveau est pris en
  compte sans éditer `main.beancount`.
- **Budgets** : `custom "budget"` compatible Fava, une directive par ligne, un
  fichier par année (`budgets/AAAA.beancount`), supersession datée :

  ```beancount
  2026-01-01 custom "budget" Expenses:Alimentation:Courses "monthly" 850.00 EUR
  2026-07-01 custom "budget" Expenses:Alimentation:Courses "monthly" 900.00 EUR ; supersession datée
  ```

  Le budget d'épargne vise les comptes `Assets:Epargne:*` destinataires (les intérêts
  annuels crédités sur le compte gonflent son « réel »).
- **Enveloppes d'épargne** : `custom "allocation" "Nom" montant` dans
  `allocations_epargnes.beancount`, la dernière valeur datée faisant foi.

Un ledger d'exemple complet et validé est fourni dans
[`examples/ledger/`](examples/ledger/) : il sert de bac à sable et de référence de
format, jamais de comptabilité réelle.

## Contribuer

Les contributions suivent une discipline stricte : spécifications avant code,
validation obligatoire, décisions d'architecture consignées.

- [`CONTRIBUTING.md`](CONTRIBUTING.md) : commandes de développement, structure du
  dépôt, signalement.
- [`AGENTS.md`](AGENTS.md) : point d'entrée des agents (architecture, pièges, workflow).
- [`openspec/`](openspec/) : comportements attendus, spec par parcours utilisateur et
  changes en cours.
- [`docs/`](docs/) : décisions d'architecture (ADR) et notes techniques, dont
  [`docs/rustledger-0.25.md`](docs/rustledger-0.25.md) sur le moteur.

## Licence

GPL-3.0-only (dépendance de rustledger, GPL-3.0 — [ADR-001](docs/ADR-001-rustledger-gpl3.md)).
Les licences des dépendances sont recensées dans
[`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md).
