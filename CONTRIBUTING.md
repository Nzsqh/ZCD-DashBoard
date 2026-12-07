# 🤝 Contributing

Thanks for wanting to help!

## Sending game data

The most useful help is real data from the game: forge readings (luck shown and the rates for each rarity), weapon stats, attachment lines. Open an issue with the **Game data** template and a screenshot. Say which gamepasses you have: 2x Luck doubles the luck shown in the forge.

## Reporting a bug

Open an issue with what you were doing, what happened, what you expected, and your Windows version.

## Contributing code

1. Fork the repo and create a branch: `git checkout -b my-feature`
2. Engine changes go in `core/` with a test: `cargo test -p zcd-core`
3. Interface changes go in `ui/`. Run `cargo run -p zcd-devserver -- dev.sqlite3 ui/dist` and `npm run dev` in `ui/` to work in a browser, then `npm run check`.
4. Open a pull request explaining what it changes.

## Golden rule

ZCD Analytics **reads** and **calculates**, nothing else. No game injection, no memory reading, no automatic clicks, farming or rerolls, no Roblox cookies or credentials. Pull requests that cross that line won't be merged: nobody should get banned for using this.
