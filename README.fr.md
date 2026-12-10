<div align="center">

# 🧟 ZCD Analytics

**Sache exactement ce que vaut ton arme dans Zombie Castle Defense. DPS boss, meilleures améliorations, cores, chances de forge et builds des autres joueurs, dans une petite appli de bureau.**

[English](README.md) · **Français**

[![Rust](https://img.shields.io/badge/moteur-Rust-b7410e?logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Tauri](https://img.shields.io/badge/appli-Tauri%202-24c8db?logo=tauri&logoColor=white)](https://tauri.app)
[![Svelte](https://img.shields.io/badge/interface-Svelte%205-ff3e00?logo=svelte&logoColor=white)](https://svelte.dev)
[![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?logo=windows&logoColor=white)](#-installation)
[![Roblox](https://img.shields.io/badge/Roblox-Zombie%20Castle%20Defense-e2231a?logo=roblox&logoColor=white)](#)
[![Licence](https://img.shields.io/badge/licence-MIT-c2185b)](LICENSE)
[![Statut](https://img.shields.io/badge/statut-alpha-f0a030)](#)

<img src="docs/home-fr.png" alt="Écran d'accueil de ZCD Analytics" width="860">

</div>

---

## ✨ Fonctionnalités

- 📸 **Depuis une capture.** Glisse ou colle une capture de ta carte d'arme : les stats sont lues sur ton PC (rien n'est envoyé), tu vérifies, c'est fait.
- 🎯 **Le vrai DPS boss.** Saisis ou fais lire les stats de ta carte d'arme : DPS boss, DPS normal et temps de tir, avec critiques, Double Shot, Giant Slayer et rechargement. Les formules suivent le codex du jeu.
- 📈 **Quoi améliorer ensuite.** Chaque stat est testée à +10 % : tu vois laquelle rapporte le plus sur *ton* build.
- ⚖️ **Comparer des builds.** Mets ton arme face à un autre build et vois d'où vient l'écart : dégâts, critiques, Double Shot, Giant Slayer, temps de tir.
- 🌐 **Builds des joueurs.** Garde ton build privé ou rends-le public, avec sa capture comme preuve. Publie en un clic et parcours ceux des autres, triés par DPS boss, filtrés par arme, rareté max (pour trouver des builds abordables) ou usage (boss, farm, hybride). Ouvre-en un pour voir exactement où il bat le tien. Le DPS est toujours recalculé dans l'appli, jamais repris de la base. Voir [docs/community.md](docs/community.md).
- 💠 **Cores.** Chaque stat de core avec sa valeur par tier, celles qui montent le DPS boss comptées dans tes chiffres, et le meilleur core à ajouter.
- 🔨 **Chances de forge.** Indique combien d'items tu places par monde : l'appli additionne la chance, estime le taux de chaque rareté à partir de vrais relevés, te dit quelle chance il faut pour viser une rareté, et s'il vaut mieux tout forger d'un coup ou en plusieurs fois.
- 📚 **Codex.** Toutes les armes, toutes les stats d'accessoires avec leur rareté minimale, et chaque règle connue du jeu avec son degré de certitude : confirmé, observé, estimé ou hypothèse.
- 🎟️ **Gamepasses.** Coche ceux que tu as (2x Chance, 2x Drops, 2x Or, 2x Niveau, 2x Raid) : les calculs de forge suivent.
- 🇫🇷🇬🇧 **Français et anglais**, au choix dans les Réglages.

<div align="center">
<img src="docs/forge-fr.png" alt="Chances de forge" width="860">
<br><br>
<img src="docs/build-fr.png" alt="Comparaison avec un build Discord" width="860">
</div>

## 🛡️ Sûr par conception

ZCD Analytics ne touche jamais au jeu. Pas d'injection, pas de lecture mémoire, pas de clic, de farm ou de reroll automatique, et il ne demande jamais ton compte Roblox. Il calcule seulement à partir des chiffres que tu saisis. La seule chose envoyée en ligne, c'est un build que tu choisis de publier, avec le pseudo que tu tapes. Chaque résultat est un calcul ou une estimation, jamais une promesse : le tirage de la forge reste fait par le serveur.

## 🚀 Installation

**Sur téléphone, ou sur n'importe quel ordinateur sans rien installer :** ouvre **[nzsqh.github.io/ZCD-DashBoard](https://nzsqh.github.io/ZCD-DashBoard/)**. Même moteur, même page Joueurs ; tes builds restent dans ce navigateur (Réglages a un bouton pour en garder une copie). Sur téléphone, tu peux l'ajouter à l'écran d'accueil.

**Sur Windows :**

1. Télécharge `ZCD.Analytics_x.y.z_x64-setup.exe` sur la page [Releases](../../releases).
2. Lance-le. Pas besoin de droits administrateur.
3. Choisis ta langue et tes gamepasses, c'est parti.

Tes données sont dans `%APPDATA%\ZCD Analytics Pro`. Celles de l'ancienne version Python sont reprises automatiquement.

### Le construire soi-même

Il faut [Rust](https://rustup.rs), [Node.js](https://nodejs.org) 20+ et les Build Tools C++ de Visual Studio. Double-clique ensuite sur `build.bat`, ou :

```
cd ui
npm ci
npm run build
cd ..
ui\node_modules\.bin\tauri build
```

L'installeur sort dans `target\release\bundle\nsis\`. Pousser un tag `v*` le construit sur GitHub et l'attache à une release.

## 🧠 Comment ça marche

```
stats de l'arme ──► modèle de DPS (critiques, Double Shot, Giant Slayer, rechargement) ──► DPS boss + meilleures améliorations
items de forge ──► chance par monde ──► interpolation entre vrais relevés ──► taux, chance nécessaire, taille de forge
```

| Dossier | Rôle |
|---|---|
| `core/` | Moteur en Rust : nombres du jeu (K, M, B, T…), DPS, empilement des accessoires, modèle de forge, farm, stockage SQLite |
| `src-tauri/` | L'appli de bureau. Une seule commande `call(cmd, args)` parle au moteur |
| `ui/` | L'interface, en Svelte. Les captures sont lues avec [Tesseract.js](https://tesseract.projectnaptha.com), embarqué |
| `server/` | Petit serveur local pour travailler sur l'interface dans un navigateur |
| `supabase/` | La base communautaire : tables, contrôles et les trois fonctions publiques |
| `seed/` | Données de départ : relevés de forge, armes, stats d'accessoires, règles connues, builds de la communauté |

## 🤝 Partenaires

Des serveurs de la communauté qui partagent ZCD Analytics avec leurs membres (aussi listés dans l'appli, dans Codex > Partenaires). Ce ne sont pas les serveurs officiels du jeu.

- **[OCT | Zombie Castle Defense](https://discord.gg/G9SCZ5h5N)** : un clan compétitif avec une communauté active, des carries gratuites et payantes (payées en tokens offerts dans le jeu).

## ❓ FAQ

**C'est autorisé ?** L'appli ne touche jamais au jeu, ne lit rien dans Roblox et n'automatise rien. C'est une calculatrice, comme un tableur qu'on garderait à côté du jeu.

**Pourquoi mon DPS en jeu est plus bas que celui de l'appli ?** L'appli donne un DPS théorique : chaque balle touche. Les tirs ratés, les déplacements et les phases du boss font baisser le vrai chiffre. Elle sert à comparer des builds et choisir ses améliorations, et là ces effets s'annulent.

**Les taux de forge sont-ils fiables ?** Ils sont interpolés entre de vrais relevés faits en jeu. Entre deux relevés ils sont proches ; en dehors, l'appli les marque *hors relevés*. Chaque nouveau relevé envoyé les améliore.

**Ma Crit Chance affiche 100 %, j'en remets ?** Non. Elle est plafonnée à 100 % et chaque arme part de 5 %, donc une ligne d'environ 95 % suffit. Une deuxième ligne de Crit Chance est perdue : prends plutôt Crit Damage, Damage ou Giant Slayer.

## 🗺️ Feuille de route

- [x] DPS boss, meilleures améliorations, comparaison de builds, calcul d'objectif
- [x] Chances de forge selon les items par monde, avec les gamepasses
- [x] Français et anglais
- [ ] Farm : or par heure lu sur l'écran du jeu pendant un run (capture d'écran uniquement)
- [ ] Accessoires : saisir ses lignes, voir les stats finales et quoi reroll en premier
- [x] Builds des joueurs : publier, parcourir, comparer
- [x] Cores : valeurs par tier, comptés dans le DPS boss, meilleur core à ajouter
- [ ] Clans : regrouper les builds par clan et par rôle d'arme

## 🙌 Un coup de main

Le modèle de forge et le codex s'améliorent à chaque vrai relevé. Si tu as des captures de forge (chance affichée et taux), des cartes d'arme ou des lignes d'accessoires, ouvre une issue avec le modèle **Game data**. Voir [CONTRIBUTING.md](CONTRIBUTING.md).

## 📄 Licence

[MIT](LICENSE). Zombie Castle Defense et ses icônes appartiennent à leurs créateurs ; ceci est un outil de fan, sans lien avec le jeu ni avec Roblox.
