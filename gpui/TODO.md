# sweep_box — UI build

A GPUI desktop app on a mock core. Projects and scan progress are simulated. The
only real filesystem interactions are the GUI folder picker and the local
preferences file.

## Done

- [x] Single root package with a `src/` layout and no workspace crates
- [x] Core data, prefs, and scan modules live directly under `src/`
- [x] Shared JSON settings: theme, accent, scan folder, remember-folder, engine toggles
- [x] GUI dark/light theme tokens, accent swatches, modal, and toast
- [x] GUI determinate scan ring and floating artifact decorations
- [x] GUI native folder picker with saved/restored scan folder
- [x] `cargo check`, `cargo clippy -D warnings`, and `cargo test` pass

## Deliberately omitted

- Real filesystem scanning / artifact deletion
- Real project data from the chosen folder (rows remain mock data)
- Database / SQLite schema until real scan history exists
- TUI frontend for now (keeps the first publish focused on the desktop app)
- Titlebar tabs and the scan-variant switcher

## Run

```sh
cargo run
```

The GUI window is fixed at 960x620. Scan is the home page; Scan runs a short
simulated progress, fills the ring, and then opens Projects.
