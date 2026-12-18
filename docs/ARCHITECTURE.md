# Architecture

```
Svelte UI (launcher/src)  <-- invoke() / events -->  Rust backend (launcher/src-tauri)
                                                          |  downloads + starts
                                                          v
                                                     Minecraft (Java) <- client mod (client-mod/)
```

## Backend (`launcher/src-tauri/src`)
| File | Job |
|---|---|
| `lib.rs` | Starts Tauri, registers every command |
| `app.rs` | App name and version |
| `error.rs` | `AppError`, the error type every command returns |
| `paths.rs` | The only place that builds data folder paths |
| `settings.rs` | Loads and saves `settings.json` |
| `state.rs` | Data shared between commands |
| `http.rs` | The shared HTTP client |
| `auth/` | Offline and Microsoft accounts, see its README |
| `instance/` | Instances and their folders; `export/` and `import/` (modpacks), see their READMEs |
| `meta/` | Minecraft and loader version lists |
| `launch/` | Downloads everything and starts the game, see its README |
| `horizon/` | Rust instances: downloads and starts Horizon, see its README |
| `content/` | Search, install and manage mods and packs, see its README |
| `screenshots/` | Screenshots the game saved, see its README |
| `servers/` | The server list (`servers.dat`) and server pings, see its README |
| `commands/` | Thin functions the UI can call |

## Frontend (`launcher/src`)
`pages/` one file per page, `components/` reusable pieces, `lib/` API wrappers, stores and
translation, `i18n/` the language files.

- `styles/`: `palettes.json` (the colour palettes, also read by Rust) and `theme.css` (light, dark,
  system). `lib/theme.ts` applies the settings to the page.
- `components/ui/`: shared building blocks (Button, Modal, Select, ContextMenu, Icon, toast…).
  Use them in every new page; see its README.
- `components/settings/`: the parts of the Settings page.
- `components/instances/`: the instance card with its right-click menu, import and export.
- `components/servers/`: the server rows and the add/edit dialog of `pages/Servers.svelte`.
- `components/browse/`: the filter bar and result card of `pages/Browse.svelte`.

**Add a palette:** add an entry with the same keys to `styles/palettes.json` and `palette.<name>`
to every file in `i18n/`.

## Data folder
`%APPDATA%\McClient\data` (Windows), `~/.local/share/mcclient` (Linux). The user can move it;
the chosen path is kept in `bootstrap.json` in the default folder.

## How to add a command
1. Write `#[tauri::command] pub fn my_thing(...) -> Result<T, AppError>` in `commands/`.
2. Register it in `lib.rs` inside `generate_handler!`.
3. Add a typed wrapper in `launcher/src/lib/api.ts`.

## How to add a page
1. Create `pages/MyPage.svelte`.
2. Add it to `PAGES` in `lib/stores.svelte.ts` and to the `{#if}` chain in `App.svelte`.
3. Add `nav.myPage` to every file in `i18n/`.
