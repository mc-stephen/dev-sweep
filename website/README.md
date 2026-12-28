# dev_sweep website

Static Astro site for the dev_sweep umbrella and the sweep_box desktop app.

## Edit first

Open `src/site.ts`:

- Replace the placeholder `REPO_URL` with the real GitHub repository URL.
- Rename `SITE.name`, `SITE.project`, and copy here if the umbrella name changes.
- Legal pages use `SITE.updated` as their "Last updated" date.

## Develop

```sh
bun install
bun run dev
```

## Build and preview

```sh
bun run build
bun run preview
```

The static output is written to `dist/`.

## Pages

- `/` — landing page with the app preview, features, build status, and open-source section
- `/report/` — bug report, feature request, question, and docs links that pre-fill GitHub issues
- `/terms/` — Terms of Use
- `/privacy/` — Privacy Policy

## Theme

Design tokens in `src/styles/global.css` mirror the desktop app
(`gpui/src/utils/core/theme.rs`): dark by default, light mode via the header
toggle, coral accent `#E85D3F`, system UI font, and Menlo for labels. The theme
choice is stored in `localStorage` under `dev-sweep-theme`; there are no
cookies, analytics, or external fonts.
