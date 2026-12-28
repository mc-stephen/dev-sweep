# sweep_box

A local build-artifact cleaner built with GPUI.

The app currently runs on a **mock core**: projects, scan progress, and sweep
results are simulated. Settings and folder preferences are real and saved to a
JSON file. No files are scanned or deleted yet.

## Project layout

```text
Cargo.toml
src/
├── main.rs       app entry and module wiring
├── data.rs       domain data, filters, and mock catalog
├── prefs.rs      persisted settings
├── scan.rs       mock scan session
├── ui/           GPUI pages and dashboard
└── utils/        theme tokens and reusable widgets
```

## Run

```sh
cargo run
```

The desktop window is fixed at 960x620. Scan is the home page; it runs a short
simulated progress, fills the ring, and then opens Projects.

## Current scope

- Mock project list, scan progress, and clean results
- Native folder picker for the scan folder
- Shared `settings.json` for theme, accent, scan folder, remember-folder, and
  engine toggles
- No database yet; SQLite will arrive when real scan history and project
  metadata are implemented

## License

MIT. See [LICENSE](LICENSE).
