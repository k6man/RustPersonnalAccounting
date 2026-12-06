# Tasks

## 1. Empreinte de bloc (B1)

- [ ] 1.1 Enregistrer au chargement une empreinte du corps logique de chaque directive, à côté de
      `(fichier, span)`, et l'exposer au writer — vérifier : `cargo test -p rpa-core`
- [ ] 1.2 Vérifier l'empreinte avant toute réécriture par span (remplacement et suppression) ;
      refus `CoreError::Writer` explicite nommant le fichier, sans écriture — vérifier :
      `cargo test -p rpa-core --test writer span_perimee_refusee`
- [ ] 1.3 Test de non-régression reproduisant la sonde : deux transactions, commentaires ajoutés en
      tête après le chargement, `remove_transaction(B)` → erreur, ledger inchangé, B présent —
      vérifier : le test ci-dessus

## 2. Écriture multi-fichiers tout-ou-rien (B2)

- [ ] 2.1 Phase de préparation : écrire tous les temporaires avant le premier rename — vérifier :
      `cargo test -p rpa-core --test writer ecriture_groupee_permission_refusee`
- [ ] 2.2 Sauvegarder les originaux et restaurer en cas d'échec de rename ou de revalidation —
      vérifier : le même test, plus `cargo test -p rpa-core --test writer`
- [ ] 2.3 Test de non-régression : transaction déplacée vers une année dont le répertoire est en
      `0555` → `Err`, aucun fichier modifié, transaction toujours dans le ledger d'origine —
      vérifier : le test ci-dessus

## 3. Commit d'un ledger invalide (B3)

- [ ] 3.1 `git_resultat` : charger puis exiger `is_valid()` ; refus citant les erreurs fatales —
      vérifier : `cargo test -p rpa-gui --test rapports_git commit_ledger_invalide`
- [ ] 3.2 Test de non-régression : assertion `balance` fausse → commit refusé, aucun commit créé,
      message contenant le code d'erreur ; avertissements seuls → commit accepté — vérifier : le
      même test

## 4. Diagnostic préexistant (M6)

- [ ] 4.1 `CleDiagnostic` : chemin relatif au répertoire du ledger (absolu seulement hors racine),
      séparateurs normalisés — vérifier : `cargo test -p rpa-core`
- [ ] 4.2 Test de non-régression : ledger avec une erreur fatale préexistante + une transaction
      valide ajoutée → écriture acceptée — vérifier :
      `cargo test -p rpa-core --test writer erreur_fatale_preexistante_ne_bloque_pas`
- [ ] 4.3 Vérifier que le message d'erreur ne contient jamais `rpa-precheck` — vérifier :
      assertion du test ci-dessus

## 5. Includes d'année (M7, M8)

- [ ] 5.1 Un seul parseur d'include (espaces, indentation, commentaire de fin de ligne tolérés),
      partagé par les includes d'année et d'allocations — vérifier : `cargo test -p rpa-core`
- [ ] 5.2 Couverture réelle : glob d'année, glob toutes années ou fichier mensuel exact ; un include
      d'un autre mois ne couvre pas l'année — vérifier :
      `cargo test -p rpa-core --test writer include_mensuel_explicite`
- [ ] 5.3 Année partiellement couverte par des includes explicites : ajouter l'include du fichier
      mensuel cible, jamais le glob (pas de double chargement) — vérifier : le même test
- [ ] 5.4 Tests de non-régression : `include  "transactions/2026/*.beancount"  ; commentaire` non
      dupliqué ; include de `01.beancount` + transaction de février → visible une seule fois dans le
      snapshot rechargé — vérifier :
      `cargo test -p rpa-core --test writer include_annee_formate_differemment` et le test 5.2

## 6. Suppression de la dernière transaction (M9)

- [ ] 6.1 Pré-vérification : contenu vide → fichier vide dans le scratch (plus de suppression) —
      vérifier : `cargo test -p rpa-core --test writer suppression_derniere_transaction`
- [ ] 6.2 Test de non-régression : fichier mensuel à une seule transaction, sans en-tête →
      suppression acceptée, fichier vide présent, ledger valide et rechargé — vérifier : le même test

## 7. Allocations — cœur (M19)

- [ ] 7.1 `allocations_file` : cible le fichier réellement inclus, y compris dans un sous-répertoire —
      vérifier : `cargo test -p rpa-core allocation_include_sous_repertoire`
- [ ] 7.2 `parse_allocations` : ignorer les devises autres que `EUR` — vérifier :
      `cargo test -p rpa-core allocation_devise_non_eur_ignoree`
- [ ] 7.3 Enveloppe datée dans le futur : la nouvelle ligne prend effet (date retenue, insertion
      après la dernière ligne de l'enveloppe) — vérifier :
      `cargo test -p rpa-core allocation_enveloppe_future_modifiable`
- [ ] 7.4 `nom_allocation` : reconnaissance indépendante de l'espacement, suppression effective des
      lignes écrites à la main — vérifier :
      `cargo test -p rpa-core remove_allocation_espacement_manuel`
- [ ] 7.5 Vérifier que les tests existants d'allocations restent verts — vérifier :
      `cargo test -p rpa-core allocations`

## 8. Allocations — interface (M19)

- [ ] 8.1 Borner la sélection après suppression d'une enveloppe — vérifier :
      `cargo test -p rpa-gui --test epargne_gui`
- [ ] 8.2 Test de non-régression : supprimer la dernière enveloppe de la liste → sélection sur la
      nouvelle dernière ligne (ou aucune si liste vide), pas d'index hors bornes — vérifier : le
      même test

## 9. Vérification et documentation

- [ ] 9.1 Marqueurs `// spec:` des scénarios ajoutés sur leurs tests — vérifier :
      `just verifier-specs`
- [ ] 9.2 Mettre à jour les commentaires de module de `writer.rs` et `allocations_writer.rs` qui
      décrivent l'ancien comportement (offset supposé fiable, écriture fichier par fichier) —
      vérifier : plus de commentaire faux
- [ ] 9.3 `just check` complet (fmt-check, clippy `-D warnings`, tests workspace, `rledger check`,
      `openspec validate`, `verifier-specs`) — vérifier : vert

## Workflow follow-up

- Passer l'archive (`openspec archive fiabiliser-ecritures-ledger`) dans le dernier commit du change.
