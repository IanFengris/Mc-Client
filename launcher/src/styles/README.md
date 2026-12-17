# styles

The look of the launcher (the "Night Sky" style of the user's website).

- `palettes.json`: the 15 colour palettes. The only place they are written down; the UI and Rust read it.
- `theme.css`: turns a palette into light, dark and system themes, plus sky, stars, focus ring, scrollbars.
- `../lib/theme.ts`: `applyTheme(settings)` writes the chosen palette and accent to the page.

**Add a palette:** add an entry with all the same keys to `palettes.json`, then add
`palette.<name>` to every file in `i18n/`. Nothing else.
