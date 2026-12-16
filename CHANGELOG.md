# Changelog

## [Unreleased]

### Removed
- The first partner server, whose clan has left Zombie Castle Defense. The Partners page stays and says when there are no partners.

## [1.0.0-alpha.2] - 2026-12-14

### Removed
- The Farm page, until gold can be read from the screen: typing the gold of every run by hand gave too little to go on. Runs already saved are kept.

### Added
- Two new rarities, Primordial (green) and Sacred (blue), above Ethereal, in builds, the Players filter and the Forge. Five world 9 forge readings are included: at that luck level only these two come out, and Sacred grows slowly with luck (45 to 47 %). There are no readings between world 8 and world 9 yet, so Sacred odds below that level are not shown.
- Partners section (menu on computers, top bar on phones), with a button that opens each partner's Discord invite.
- Feedback: players send a bug, an idea or an opinion (with an optional rating and Discord or Roblox name) from the menu, the phone's top bar or Settings. Only the admin key can read them, in Settings.
- Web version for phones and any computer: the same engine, compiled to WebAssembly, runs in the browser. Builds and settings stay in that browser (with a button to save and load a copy); the Players page and publishing use the same database as the desktop app. On a phone the menu moves to the bottom of the screen.
- Cores: the 16 core stats with their value at each tier (1 to 8) in the Codex. Fit up to 7 cores on your build; Burn, Long Shot, Close Combat, Combo and Ammo Saver count in boss DPS. Home lists the best core to add, and a setting sets your usual distance to the boss.
- My build: your current weapon, shown on Home. Screenshots are read in two passes (whole image, then the stat lines enlarged), which fixes small numbers like "311" or "110". Drop, paste or pick a screenshot of the weapon card and the stats are filled in. Reading happens on the PC (Tesseract, bundled), nothing is uploaded unless the build is public.
- Publish a build: enter another player's build (a clanmate) from their screenshot without touching your own.
- A public build is published with its screenshot from the Publish a build page; My build stays on the computer. There is one published build per player name and weapon: publishing the same one again updates it, so a whole clan can be entered from one computer.
- Head to head: from the Players page, compare your build with any published one, both screenshots side by side, stat by stat, where the gap comes from and what one stat would need to match it.
- Players page: builds published by players, sorted by boss DPS, filtered by weapon, max rarity and use. DPS is recalculated in the app from the published stats.
- Publish button on the Build page (player name, use, note). Your own builds can be deleted from the computer that published them; others can be reported.
- Community database on Supabase (`supabase/schema.sql`) with stat checks, spam limits and hidden tokens. Setup in `docs/community.md`.
- Codex fully translated: attachment stats in French, game rules and weapons in English. Example build names follow the language too.
- Saved builds can be removed from the comparison list.
- Moderation for the database owner: with an admin key (only its hash is stored online), the Players page can delete, hide, show again or replace the screenshot of any build.

### Changed
- Rarities use their English names everywhere (Supreme, Eternal, Divine, Transcendent); the French interface still shows the French names. Saves from earlier versions are read as before.
- `construire.bat` is now `build.bat`.

## [1.0.0-alpha.1] - 2026-12-07

Rewritten from scratch: Rust engine, Tauri desktop app, new interface.

### Added
- Boss DPS, normal DPS and firing time from your weapon's stats, plus the stats that pay off most.
- Goal calculator: the value one stat needs to reach a target DPS.
- Build comparison, with the gap split factor by factor.
- Forge: total luck from your items per world, estimated rates per rarity, luck needed for a target, best forge size.
- Farm: start/stop timer, runs, best zones ranked by gold per hour.
- Codex: weapons, attachment stats and every known game rule with its status (confirmed, observed, estimated, hypothesis).
- Gamepasses (2x Luck, 2x Drops, 2x Coins, 2x Level, 2x Raid), English and French interface.
- Two community builds from Discord to compare with: Frostbite Barrett and Galaxy Deagle (Ethereal).
- Data from the previous Python version is imported on first launch.

### Changed
- Crit Chance is capped at 100 %, confirmed in game: one attachment line of about 95 % is enough, a second one is wasted.

### Not yet
- Reading the game screen (gold, wave) and the attachment reroll advisor are coming in a later version.
