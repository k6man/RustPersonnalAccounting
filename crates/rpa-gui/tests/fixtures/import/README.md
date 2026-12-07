# Fixtures d'import — données fictives

Ces relevés sont **entièrement synthétiques**. Les tiers, montants, comptes
bancaires et identifiants FITID sont inventés ; aucun IBAN, numéro de carte ni
identifiant réel n'y figure.

Ils couvrent les neuf profils livrés dans `examples/ledger/importers.toml` :

| Fichier | Profil |
|---|---|
| `credit-mutuel-2026-04.csv` | `credit-mutuel-csv` |
| `boursorama-2026-04.csv` | `boursorama-csv` |
| `lcl-2026-04.csv` | `lcl-csv` |
| `bnp-2026-04.csv` | `bnp-csv` |
| `generic-eur-2026-04.csv` | `generic-euro-csv` |
| `generic-usd-2026-04.csv` | `generic-usd-csv` |
| `credit-mutuel-2026-04.ofx` | `credit-mutuel-ofx` |
| `boursorama-2026-04.ofx` | `boursorama-ofx` |
| `bnp-2026-04.ofx` | `bnp-ofx` |

Chaque relevé contient deux dépenses d'avril 2026 : une boulangerie sans
correspondance marchande et un abonnement `NETFLIX`. Les dates et montants
diffèrent d'un profil à l'autre pour que les doublons ne se confondent pas.
