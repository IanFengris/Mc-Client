# components/settings

The parts of the Settings page that are too big to live in `pages/Settings.svelte`.

- `AppearanceCard.svelte`: palette, theme, accent, background image, language.
- `StylePicker.svelte`: the grid of palette previews.
- `AccentPicker.svelte`: "Match style" or a custom colour.

All changes go through `updateSettings` in `lib/stores.svelte.ts`.
