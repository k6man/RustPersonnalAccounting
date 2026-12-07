# Design — éprouver l'import réel

## Context

Voir `proposal.md` — Why. Le worker expose déjà le chemin nécessaire :
`demarrer`, `Command::Importer`, `Command::ImporterEcrire`,
`LoadOutcome::Importe`, `TransactionImportee::vers_brouillon` et le parseur
public. `rledger` est épinglé à 0.25.0 et présent en CI.

### Constat initial (2026-12-07, corrigé)

- 9 profils livrés, 0 avec `default_expense` ou `default_income` explicite.
- Le moteur utilisait donc `Expenses:Unknown` et `Income:Unknown` comme comptes
  de contrepartie par défaut ; aucun des deux n'était ouvert dans
  `examples/ledger/accounts.beancount`.
- Les 6 profils CSV activent `use_merchant_dict = true` ; les 27 comptes de
  contrepartie du dictionnaire (`Expenses:Groceries`, `Expenses:Shopping`,
  etc.) n'étaient pas ouverts.
- Conséquence : l'extraction produisait une preview, mais le writer refusait
  l'écriture pour compte non ouvert.

Le correctif `debloquer-import-livre`, archivé, a explicité les replis CSV vers
`Expenses:Divers` / `Income:Autres` et ouvert les 27 comptes du dictionnaire.
L'extraction brute des six CSV confirme ces chemins ; la sonde Rust est branchée
dans `import_reel.rs`, qui vérifie tous les comptes de posting des neuf profils.

### Constat OFX (2026-12-07, bloquant)

Les trois profils OFX ignorent `default_expense` et `default_income` : la
sortie réelle de `rledger extract` reste

```text
  Assets:BNP:CompteCourant  -12.58 EUR
  Expenses:Unknown
```

`Expenses:Unknown` et `Income:Unknown` ne sont pas ouverts. L'écriture E2E OFX
ne peut donc pas aboutir. Le correctif `ouvrir-replis-ofx`, archivé, ouvre ces
deux comptes techniques ; ce change ne modifie ni les profils ni le plan de
comptes.

### Bug de lancement Tokio (2026-12-07, corrigé)

Le premier E2E a révélé que `Command::Importer` paniquait : `cmd.output()`
créait le processus avant l'entrée dans le runtime Tokio (« there is no reactor
running »). Le worker construit pourtant un runtime courant. Le correctif
appelle `cmd.output()` **dans** `rt.block_on(async { … })`, ce qui rétablit le
comportement déjà spécifié de l'import. Le test E2E sert de non-régression.

## Goals / Non-Goals

**Goals :**

- Tester les **neuf profils livrés** avec des relevés synthétiques
  représentatifs de leurs options CSV/OFX.
- Utiliser `examples/ledger/importers.toml` sans substitution.
- Vérifier d'abord, sans écrire, que chaque compte de contrepartie produit par
  l'extraction existe dans le plan de comptes.
- Documenter précisément tout blocage et le rattacher à `debloquer-import-livre` ou, s'il est nouveau, à un correctif séparé.
- Après levée du blocage, prouver le chemin complet jusqu'au ledger rechargé et
  le marquage des doublons.

**Non-Goals :**

- Aucune configuration d'import de test, aucun compte de repli substitut.
- Aucune ouverture de compte, aucun changement de profil ou de writer dans ce
  change.
- Pas de test de prix `@` / coût `{}` ni de métadonnées de posting.
- Pas de nouveau scénario de spec ni de réduction de la dette (68 reste 68).

## Decisions

### 1. Fixtures pour les neuf profils

Les fichiers vivent dans `crates/rpa-gui/tests/fixtures/import/`, jamais dans
`examples/ledger/`. Le README local indique que tiers, montants, comptes
bancaires et FITID sont inventés.

| Fichier | Profil livré | Options exercées |
|---|---|---|
| `credit-mutuel-2026-04.csv` | `credit-mutuel-csv` | `;`, `%d/%m/%Y`, `fr_FR`, tiers |
| `boursorama-2026-04.csv` | `boursorama-csv` | `,`, `%Y-%m-%d`, `fr_FR` |
| `lcl-2026-04.csv` | `lcl-csv` | `;`, date française, `invert_amounts` |
| `bnp-2026-04.csv` | `bnp-csv` | colonnes `Débit` / `Crédit` |
| `generic-eur-2026-04.csv` | `generic-euro-csv` | `,`, ISO, `en_US` |
| `generic-usd-2026-04.csv` | `generic-usd-csv` | `%m/%d/%Y`, `en_US`, USD |
| `credit-mutuel-2026-04.ofx` | `credit-mutuel-ofx` | OFX, FITID |
| `boursorama-2026-04.ofx` | `boursorama-ofx` | OFX, FITID |
| `bnp-2026-04.ofx` | `bnp-ofx` | OFX, FITID |

Chaque relevé contient deux ou trois opérations aux dates d'avril 2026 après
l'assertion de contrôle du 2026-04-01.

### 2. Configuration livrée, aucune substitution

Le test copie `examples/ledger/` dans un scratch, y compris
`importers.toml`, et vérifie que la résolution du worker pointe bien sur ce
fichier copié. Aucun profil de test, aucun `default_expense`, aucun
`use_merchant_dict = false` n'est injecté.

Cette contrainte est volontaire : elle teste ce que l'utilisateur reçoit. Si la
configuration livrée ne permet pas l'écriture, c'est un défaut à documenter, pas
un détail à masquer.

### 3. Porte bloquante : extraction seule avant écriture

Pour chaque profil, le helper lance `Command::Importer` sur sa fixture, attend
`Importe`, puis :

1. collecte tous les comptes de posting de la preview ;
2. charge le snapshot du ledger scratch et construit l'ensemble des comptes
   ouverts ;
3. vérifie que chaque compte produit existe ;
4. vérifie aussi les comptes de repli effectifs (`default_expense` /
   `default_income` du profil ou défauts moteur) ;
5. n'écrit rien.

Si un compte manque, la sonde s'arrête avec un message qui liste profil, compte,
fichier et transaction. Le constat a été ajouté à `design.md`/`GAPS.md` et les
correctifs séparés ont été archivés : `debloquer-import-livre` pour les CSV,
`ouvrir-replis-ofx` pour les OFX. Les tests E2E d'écriture OFX ont été ajoutés
après l'archivage de ce second correctif.

### 4. Tests E2E après levée du blocage

Une fois les comptes de contrepartie ouverts par `debloquer-import-livre` et
`ouvrir-replis-ofx`, le helper envoie `Command::ImporterEcrire`, attend `Ecrit`,
recharge le ledger et vérifie :

- date, libellé, tiers et compte cible ;
- montant signé et devise (EUR ou USD) ;
- contrepartie présente dans le plan de comptes ;
- transaction dans le snapshot et dans le fichier mensuel ;
- variation du solde du compte cible égale à la somme importée.

Les assertions ne dépendent pas d'une catégorie marchande précise : le compte de
contrepartie doit être ouvert, pas identique à une valeur figée.

### 5. Réimport et absence de `rledger`

Après la première écriture, le même fichier est réimporté sans `--existing` :
le worker marque localement les transactions déjà présentes via
`marquer_doublons`, ce qui vérifie le drapeau sans dépendre du filtrage amont du
moteur. Le test ne réécrit rien.

Si `rledger` est absent, le test l'annonce explicitement et s'arrête, comme le
test existant de compatibilité du fichier d'exemple. La CI doit fournir le
binaire épinglé ; l'écart entre ce contrat et le saut silencieux actuel est
consigné dans `openspec/GAPS.md`.

## Risks / Trade-offs

- **Blocage des comptes de contrepartie** → levé par `debloquer-import-livre`
  puis `ouvrir-replis-ofx`, qui ouvrent les replis CSV et OFX ; le change
  déroule sa sonde puis ses tests E2E.
- **Fixtures trop éloignées des profils** → chaque fixture est associée à un
  profil livré et à ses options exactes, vérifiées par la preview.
- **Catégorisation instable** → aucune assertion sur une catégorie précise ;
  seuls les comptes ouverts et les montants sont vérifiés.
- **Un test révèle un autre écart** → documenter et ouvrir un correctif séparé,
  sans modifier le comportement ici.

## Migration Plan

Aucune migration. Le change ajoute des fixtures, une sonde et des tests, et
corrige le lancement Tokio du worker. Les blocages de configuration sont levés
et archivés. La dette de traçabilité reste à 68.
