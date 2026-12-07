# Design — aligner la documentation

## Contexte

La revue 0.2.2 a comparé specs, README et code. Chaque écart est soit une spec périmée, soit une
promesse jamais implémentée. Le lot 4 ne change pas le produit : il rend la documentation vraie,
sauf la barre d'aide dont le texte est visible à l'écran.

## Décisions

### D1 — La spec suit le code quand le comportement est testé et voulu

Les neuf onglets (dont Import et Épargne / Allocations) sont couverts par des tests (`F8` → Import,
`F9` → Épargne). La spec et la barre d'aide sont corrigées ; l'application ne perd pas d'écran.

### D2 — Les promesses non implémentées sont retirées, pas inventées

- La « note d'avertissement sur les intérêts » du budget d'épargne n'existe pas et n'est pas
  demandée par ailleurs : la spec la retire. Le budget sur `Assets:Epargne:*` reste exigé.
- La « span d'octets » des directives n'existe pas (`SourceRef { file, line }`) et l'édition
  chirurgicale fonctionne sur fichier + ligne : la spec décrit cette réalité.

### D3 — Décrire le comportement réel de l'include manquant

Rustledger ne fait pas échouer le chargement : il renvoie un ledger chargé avec `E0001`
(`is_valid()` faux), et `rpa check` sort en 1 (`crates/rpa-core/tests/cli.rs`,
`check_include_manquant_sort_en_un`). La spec `ouvrir-ledger` le dit désormais, sans prétendre à
un `CoreError` fatal.

### D4 — `regler-application` documente tout le fichier de préférences

`profil_import_defaut` est sérialisé, relu et documenté dans le README. La spec l'ajoute au
contenu autorisé (chemin du ledger, rollover, profil d'import), avec un scénario.

### D5 — Le README décrit l'usage actuel du journal

Un clic sélectionne la ligne (pour les boutons et le clavier) ; les actions passent par
`[ Modifier ]` et `[ Supprimer ]`, la suppression restant confirmée par modale. Le README ne
promet plus de double-clic.

### D6 — GAPS est mis à jour à la main, à la mesure

Le script `just verifier-specs` donne les chiffres ; `just verifier-specs-dette` régénère la liste.
GAPS cite la mesure du jour (225 / 142 / 83) et rappelle que la liste ne peut que rétrécir.

## Risques

- Un chiffre de GAPS périmé au prochain change : le contrôle `just check` échoue si la liste de
  dette est obsolète, ce qui force sa mise à jour.
- Le texte d'aide est une copie UI : un test de buffer vérifie qu'il mentionne `Ctrl+1..9`.
