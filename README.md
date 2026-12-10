<div align="center">

# 🧟 ZCD Analytics

**Know exactly what your gun is worth in Zombie Castle Defense. Boss DPS, best upgrades, cores, forge odds and other players' builds, in one small desktop app.**

**English** · [Français](README.fr.md)

[![Rust](https://img.shields.io/badge/engine-Rust-b7410e?logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Tauri](https://img.shields.io/badge/app-Tauri%202-24c8db?logo=tauri&logoColor=white)](https://tauri.app)
[![Svelte](https://img.shields.io/badge/UI-Svelte%205-ff3e00?logo=svelte&logoColor=white)](https://svelte.dev)
[![Windows](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?logo=windows&logoColor=white)](#-installation)
[![Roblox](https://img.shields.io/badge/Roblox-Zombie%20Castle%20Defense-e2231a?logo=roblox&logoColor=white)](#)
[![License](https://img.shields.io/badge/license-MIT-c2185b)](LICENSE)
[![Status](https://img.shields.io/badge/status-alpha-f0a030)](#)

<img src="docs/home.png" alt="ZCD Analytics home screen" width="860">

</div>

---

## ✨ Features

- 📸 **From a screenshot.** Drop or paste a screenshot of your weapon card: the stats are read on your PC (no upload), you check them, done.
- 🎯 **Real boss DPS.** Type in or read the stats from your weapon card and get boss DPS, normal DPS and firing time, with crits, Double Shot, Giant Slayer and reload all counted. The formulas match the in-game codex.
- 📈 **What to upgrade next.** Every stat is tested at +10 %, so you see which one pays off most for *your* build, not in general.
- ⚖️ **Compare builds.** Put your gun next to any other build and see where the gap comes from: damage, crits, Double Shot, Giant Slayer, firing time.
- 🌐 **Players' builds.** Keep your build private or make it public, with its screenshot as proof. Publish in one click and browse everyone else's, sorted by boss DPS, filtered by weapon, max rarity (to find affordable builds) or use (boss, farm, hybrid). Open one to see exactly where it beats yours. DPS is always recalculated in the app, never taken from the database. See [docs/community.md](docs/community.md).
- 💠 **Cores.** Every core stat with its value per tier, the ones that raise boss DPS counted in your numbers, and the best core to add next.
- 🔨 **Forge odds.** Enter how many items you place from each world: the app adds up the luck, estimates the rate for every rarity from real readings, tells you how much luck you need for a target and whether to forge all at once or in small batches.
- 📚 **Codex.** All weapons, all attachment stats with their minimum rarity, and every known game rule with how sure we are of it: confirmed, observed, estimated or hypothesis.
- 🎟️ **Gamepasses.** Tick the ones you own (2x Luck, 2x Drops, 2x Coins, 2x Level, 2x Raid); forge numbers follow.
- 🇬🇧🇫🇷 **English and French**, switchable in Settings.

<div align="center">
<img src="docs/forge.png" alt="Forge odds" width="860">
<br><br>
<img src="docs/build.png" alt="Build comparison with a Discord build" width="860">
</div>

## 🛡️ Safe by design

ZCD Analytics never touches the game. No injection, no memory reading, no automatic clicks, farming or rerolls, and it never asks for your Roblox account. It only calculates from numbers you type in. The only thing it sends online is a build you choose to publish, with the name you type. Every result is a calculation or an estimate, never a promise: the forge roll is still made by the server.

## 🚀 Installation

**On a phone, or any computer without installing:** open **[nzsqh.github.io/ZCD-DashBoard](https://nzsqh.github.io/ZCD-DashBoard/)**. Same engine, same Players page; your builds stay in that browser (Settings has a button to save a copy). On a phone you can add it to the home screen.

**On Windows:**

1. Download `ZCD.Analytics_x.y.z_x64-setup.exe` from the [Releases](../../releases) page.
2. Run it. No admin rights needed.
3. Pick your language and gamepasses, and you're in.

Your data lives in `%APPDATA%\ZCD Analytics Pro`. Data from the previous Python version is picked up automatically.

### Build it yourself

You need [Rust](https://rustup.rs), [Node.js](https://nodejs.org) 20+ and the Visual Studio C++ Build Tools. Then double-click `build.bat`, or:

```
cd ui
npm ci
npm run build
cd ..
ui\node_modules\.bin\tauri build
```

The installer lands in `target\release\bundle\nsis\`. Pushing a `v*` tag builds it on GitHub and attaches it to a release.

## 🧠 How it works

```
weapon stats ──► DPS model (crits, Double Shot, Giant Slayer, reload) ──► boss DPS + best upgrades
forge items ──► luck per world ──► interpolation between real readings ──► rates, luck needed, batch size
```

| Folder | Role |
|---|---|
| `core/` | Engine in Rust: game numbers (K, M, B, T…), DPS, attachment stacking, forge model, farm stats, SQLite storage |
| `src-tauri/` | The desktop app. A single `call(cmd, args)` command talks to the engine |
| `ui/` | The interface, in Svelte. Screenshots are read with [Tesseract.js](https://tesseract.projectnaptha.com), bundled |
| `server/` | Tiny local server to work on the interface in a browser |
| `supabase/` | The community database: tables, checks and the three public functions |
| `seed/` | Starting data: forge readings, weapons, attachment stats, known rules, community builds |

## 🤝 Partners

Community servers that share ZCD Analytics with their members (also listed in the app, under Codex > Partners). They are not the official game server.

- **[OCT | Zombie Castle Defense](https://discord.gg/G9SCZ5h5N)**: a competitive clan with an active community, free and paid carries (paid with tokens gifted in the game).

## ❓ FAQ

**Is it allowed?** It never touches the game, reads nothing from Roblox and automates nothing. It's a calculator, like a spreadsheet you'd keep next to the game.

**Why is my in-game DPS lower than the app's?** The app gives theoretical DPS: every bullet hits. Missed shots, movement and boss phases lower the real number. It's made to compare builds and pick upgrades, where those effects cancel out.

**How sure are the forge rates?** They are interpolated between real readings taken in game. Between two readings they're close; outside them the app marks the rate as *beyond readings*. Each new reading you send makes them better.

**Crit Chance shows 100 %, should I add more?** No. It's capped at 100 % and every gun starts at 5 %, so one line of about 95 % is enough. A second Crit Chance line is wasted: take Crit Damage, Damage or Giant Slayer instead.

## 🗺️ Roadmap

- [x] Boss DPS, best upgrades, build comparison, goal calculator
- [x] Forge odds from items per world, with gamepasses
- [x] English and French
- [ ] Farm: gold per hour read from the game screen during a run (screen capture only)
- [ ] Attachments: type your lines, see the final stats and what to reroll first
- [x] Players' builds: publish, browse, compare
- [x] Cores: values per tier, counted in boss DPS, best core to add
- [ ] Clans: group builds by clan and weapon role

## 🙌 Help wanted

The forge model and the codex get better with every real reading. If you have forge screenshots (luck shown and rates), weapon cards or attachment lines, open an issue with the **Game data** template. See [CONTRIBUTING.md](CONTRIBUTING.md).

## 📄 License

[MIT](LICENSE). Zombie Castle Defense and its icons belong to their creators; this is a fan-made tool, not affiliated with the game or Roblox.
