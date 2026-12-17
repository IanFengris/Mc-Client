# components/ui

Shared building blocks, one component per file. Colours come from `styles/theme.css`, so they follow
the chosen palette and theme. Each file's `$props()` lists what it accepts.

| File                                              | Use it for                                                        |
| ------------------------------------------------- | ----------------------------------------------------------------- |
| `Button`, `IconButton`                            | Actions. Variants: default, `primary` (glossy), `ghost`, `danger` |
| `Card`                                            | Glassy box with an optional title                                 |
| `Modal`, `ConfirmDialog`                          | Dialogs: `bind:open`                                              |
| `TextField`, `Select`, `Toggle`, `Slider`, `Tabs` | Form controls                                                     |
| `Badge`, `EmptyState`, `Spinner`                  | Status                                                            |
| `ContextMenu`                                     | Right-click menu: `bind:this`, then `show(event)`                 |
| `toast.svelte.ts` + `Toasts`                      | `toast(message, kind)`; `Toasts` is mounted once in `App.svelte`  |
| `Icon`                                            | Inline SVG icons; add a path to `PATHS` for a new one             |
