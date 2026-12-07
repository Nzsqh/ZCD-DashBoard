# État du projet — ZCD Analytics 1.0.0-alpha.1 (7 décembre 2026)

## Vérifié
- Moteur Rust : 12 tests passent (DPS Pistol / AK / ancien AK reproduits, empilement additif, forge, farm, API de bout en bout).
- Interface : `svelte-check` sans erreur ni avertissement, build Vite OK.
- Application Tauri compilée et lancée sous Linux (Xvfb) : la fenêtre s'ouvre, la base est créée, l'API répond via `invoke`.
- Pages testées dans un navigateur (Playwright) : accueil, build + comparaison + objectif, forge, farm (ajout d'un run), codex, réglages, FR et EN.

## Pas encore vérifié
- Installeur Windows : il doit être produit par le workflow GitHub Actions `release.yml` (pas de Windows ici).

## Par rapport à la version Python 0.8
| Fonction | État |
|---|---|
| DPS, leviers, comparaison, objectif | repris |
| Forge (taux, chance nécessaire, taille de forge, relevés) | repris |
| Farm : chrono, runs, classement des zones | repris |
| Codex, réglages, gamepasses, FR/EN, accueil | repris |
| Reprise des données Python | automatique au premier lancement |
| Capture d'écran / OCR, lecture auto de l'or | phase 2 (besoin d'une capture « écran pendant un run ») |
| Édition des accessoires, conseiller de reroll | phase 2 (moteur prêt : commande `stack`) |
| Builds des autres joueurs / clans | dépend d'une API officielle (ticket Discord) |
