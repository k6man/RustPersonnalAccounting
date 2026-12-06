# Sécurité

Ce logiciel gère une comptabilité personnelle : les fichiers du ledger (montants,
IBAN, noms de tiers, SIREN/SIRET, relevés bancaires exportés) sont des **données
sensibles**. Ce document dit comment signaler un problème, et ce que le projet
protège — ou non.

## Versions prises en charge

| Version | Support |
|---|---|
| 0.2.x (dernière release) | correctifs de sécurité |
| antérieure à 0.2.0 | plus de correctifs — mettez à jour |

Les correctifs partent de `develop` et sont livrés par une release `vX.Y.Z` depuis
`main` (`rpa`, `rpa-tui` pour Linux x86_64 et macOS arm64/x86_64, plus
`SHA256SUMS`). `rpa --version` donne la version utilisée.

## Signaler une vulnérabilité

**Ne publiez pas les détails dans une issue publique**, et n'y joignez jamais un
ledger réel.

1. Utilisez le signalement privé GitHub : onglet **Security** →
   **Report a vulnerability**. L'avis reste visible du seul responsable.
2. Si ce canal n'est pas proposé, ouvrez une issue **sans aucun détail
   technique** pour demander un canal privé, et attendez la réponse avant
   d'envoyer quoi que ce soit.

Précisez : version (`rpa --version`), système et architecture, étapes de
reproduction, effet observé, et, si c'est nécessaire pour reproduire, un **ledger
minimal fictif** — jamais de données du foyer, même tronquées.

Projet personnel, sans engagement de délai ni programme de prime : le signalement
est traité au mieux, la correction est publiée dans une release suivante et
mentionnée au `CHANGELOG.md` si vous le souhaitez.

## Ce qui relève d'un signalement de sécurité

- **Écriture hors du chemin prévu** : traversée de répertoire, fichier écrasé ou
  supprimé, include injecté dans `main.beancount`, écriture non atomique laissant
  un ledger incohérent.
- **Exécution de code ou de commande** à partir d'un contenu non fiable (ledger,
  relevé CSV importé, nom de fichier, configuration TOML).
- **Fuite de données hors de la machine** : le ledger est local, toute
  transmission serait un défaut.
- **Vulnérabilité d'une dépendance** qui affecte effectivement le logiciel.

## Ce qui n'en relève pas

- **Binaires non signés ni notarifiés** : état connu des releases (note Gatekeeper
  dans le README), pas une vulnérabilité.
- **Accès aux fichiers que vous autorisez** : l'application travaille avec les
  droits de votre compte ; un ledger lisible par d'autres utilisateurs de la
  machine relève des permissions locales.
- **Résultat comptable faux** (budget mal agrégé, arrondi, import mal converti) :
  c'est un bug — une issue avec un exemple fictif suffit.
- **Perte du ledger** : les writers écrivent de façon atomique, mais la sauvegarde
  reste le versionnement de votre vrai ledger (dépôt git séparé, ADR-004).

## Données et confidentialité

- `examples/ledger/` ne contient que des **données fictives** (personnes
  anonymisées, montants inventés) : c'est le ledger de recette du logiciel, validé
  en CI. N'y saisissez jamais de données réelles et ne vous en servez pas comme
  sauvegarde.
- Le **vrai ledger** vit hors du dépôt, dans sa propre arborescence (ADR-004) : le
  dépôt de code n'en contient aucune copie.
- Les crates du projet n'embarquent pas de client HTTP : l'application lit et écrit
  des fichiers locaux, interroge le dépôt git du ledger via libgit2 et passe par le
  sélecteur de fichiers du système. Aucune donnée comptable n'est envoyée à un
  service distant.
- Les réglages (chemin du ledger, rollover par famille, profil d'import) vivent
  dans `~/.config/RustPersonnalAccounting/config.toml`, jamais dans le ledger.

## Dépendances et licence

- La CI exécute `cargo audit` (avis de sécurité) et `cargo deny` (avis, licences,
  bans, sources) à chaque push sur `main` et `develop`.
- `rustledger` est épinglé exactement (`=0.25.0`) et l'API publiée diverge du dépôt
  amont ; les écarts connus sont consignés dans `docs/rustledger-0.25.md`. Ne
  mettez pas à jour cette dépendance sans lire son CHANGELOG.
- Licence **GPL-3.0-only** (ADR-001). Ajouter une dépendance GPL-incompatible est un
  défaut de conformité : signalez-le par une issue.
