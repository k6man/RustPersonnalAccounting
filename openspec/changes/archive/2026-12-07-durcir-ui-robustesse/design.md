# Design — durcir l'interface et les états d'erreur

## Contexte

Les quatre constats visent des états transitoires : l'import après succès, le chargement d'une
config corrompue, l'arrêt de l'application, et les bornes du budget. Aucun n'est visible dans les
tests actuels, qui s'arrêtent au cas nominal.

## Décisions

### D1 — L'import réussi rend l'écran utilisable

`reset_apres_ecriture` remet aussi `en_chargement = false`, `derniere_erreur = None` et un message
de succès. L'application continue d'aller au Journal après l'écriture ; revenir sur Import montre un
écran prêt pour un nouvel import. Le scénario « Écriture réussie » rejoint « État de l'écran
Import », qui promettait déjà un écran utilisable après tout résultat.

### D2 — Un TOML illisible n'est pas écrasé

`Config::charger_de` retient l'erreur de parsing dans un champ non sérialisé (`corrompu: bool`) en
plus des valeurs par défaut. `sauver_vers` refuse alors d'écrire et renvoie un message demandant de
corriger ou supprimer le fichier ; l'application l'affiche en flash. Le fichier fautif reste intact,
avec ses commentaires et ses clés inconnues. `chercher`/`charger` restent tolérants : l'app démarre
toujours.

### D3 — Restauration du terminal par garde et hook de panic

Un garde `Drop` (créé avant `enable_raw_mode`) exécute `disable_raw_mode`, `LeaveAlternateScreen`,
`DisableMouseCapture` et `show_cursor`, chacun indépendamment des autres (un échec ne saute pas les
suivants). Un `std::panic::set_hook` chaîne le hook précédent puis laisse le garde s'exécuter : le
terminal revient en mode cooked sur panic comme sur erreur de démarrage (`?` avant la boucle).

### D4 — Bornes du budget sans panic

`BudgetGrid::build` construit un mois seulement si `month_start` et `month_start_exclusive`
renvoient `Some` ; une année hors calendrier donne une grille vide, jamais une panic.
`month_start_exclusive` borne le mois à `1..=12` (0 et 13 → `None`). Dans la vue, ↓ déplace la
sélection et fait avancer le défilement quand elle sort de la fenêtre, comme le tableau de bord.

## Risques

- Refuser la sauvegarde d'une config corrompue empêche de « réparer en écrasant » : le message doit
  indiquer le chemin exact du fichier et la marche à suivre.
- Le hook de panic ne doit pas masquer la panic : il appelle le hook précédent et laisse le
  déroulement se terminer.
