# Tickets: finish the to-do list, website styles, new in-game UI, skins

## Context
The user wants the open to-do list done in one run, without stopping: everything still marked "not built" in `README.md` / `docs/PLAN.md`:
- M7 import/export and modpacks
- M8 screenshots
- M9 skins
- M10 server list
- M11 Discord Rich Presence and auto-updater
- M12 Rust instances (Horizon)

On top of that:
- **Launcher look = the user's website** (`C:\Users\vince\OneDrive\Desktop\Website`). Copy the "Night Sky" look from `public/css/night.css` (glassy cards, sky gradient, glossy uppercase primary buttons with a shine sweep, big radii, bold uppercase section titles). The user can switch between its **15 palettes** in Settings: crimson, ember, mocha, gold, forest, mint, aurora, ocean, night, midnight, amethyst, synthwave, rose, steel, onyx. Settings also offer theme light/dark/system and an accent ("match style" or a custom colour). The user chose palettes only, no Paper/Pastel/Graphite.
- **In-game UI without vanilla buttons**, coloured with the palette chosen in the launcher. This applies to **our screens only** (Right-Shift menu, module settings, Reconnect buttons). Vanilla title, pause and options screens stay.
- **Skins page modelled on NoRisk's** (layout and flow, our own code and style).
- **Remove minimap and waypoints** from the client mod.
- Work is split into **tickets for subagents, each checked by a reviewer agent**. Prompts are detailed and demand structured, maintainable code.

Rules from `docs/PLAN.md` §0 still apply:
- English only; German only in `de.json` / `de_de.json`.
- Small files, one feature per folder, a README per feature folder.
- No unwrap outside tests, named constants, readable errors.
- Commit per step, **never push**.
- Commit trailer: `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.

## How the work runs
- **Tickets** run as `general-purpose` agents with `isolation: "worktree"`, in **waves** (at most 4 at once, because each worktree compiles Rust/Gradle and the PC is shared).
- **Review loop per ticket**:
  1. The implementer finishes and commits in its worktree.
  2. A **reviewer agent** (`general-purpose`, told it is read-only) reviews that branch's diff against the ticket and the rules below. It returns findings ranked by severity.
  3. I send the findings back to the implementer (SendMessage), which fixes them and commits.
  4. If needed, a second review runs, then I merge.
- **Merging** is done by me. Expected conflicts are only registration lines: `lib.rs` `generate_handler!`, `api.ts`, `types.ts`, `en.json`/`de.json`, `App.svelte` page chain, `stores.svelte.ts` `PAGES`, `Sidebar`. Resolve by keeping both sides.
- **After each merge** run the full checks (Verification) on `main`, then delete the worktree (literal path, `\\?\` prefix for long paths) and the branch.

### Wave order
| Wave | Tickets | Why this order |
|---|---|---|
| 0 (me) | T0 remove minimap + waypoints | small, touches Modules.java that T9 also touches |
| 1 | T1 design foundation, T9 in-game UI | everything in the launcher builds on T1's components; T9 is independent Java |
| 2 | T2 restyle existing pages, T3 skins, T4 screenshots, T5 servers | all need T1's components |
| 3 | T6 import/export, T7 Discord + updater, T8 Horizon | |
| 4 (me) | launcher writes the in-game theme file (T9 launcher part), docs, README, final full test | needs T1 + T9 merged |

## Prompt header every implementer gets (copy verbatim, then the ticket)
```
You work in a git worktree of the McClient repo (Rust/Tauri 2 + Svelte 5 runes + Tailwind v4 launcher in launcher/,
Fabric client mod with Stonecutter in client-mod/). Read docs/PLAN.md §0 (hard rules), docs/ARCHITECTURE.md and the
README.md of every folder you touch BEFORE writing code. Follow the existing patterns you find there.

Code rules (a normal person must be able to maintain this):
- English only in code, comments, UI strings, commits. UI strings go into launcher/src/i18n/en.json AND de.json
  (German translation), never hard-coded. Mod strings go into assets/mcclient/lang/en_us.json AND de_de.json.
- One feature = one folder. Files < ~300 lines, functions < ~50 lines. Clear names, no abbreviations.
- Doc comment on every public fn/struct/command/component (1-2 lines). Inline comments only for "why".
- No unwrap()/expect() outside tests. Every AppError message says what happened and what to do next.
- Constants for URLs, limits and ids at the top of the module. No secrets in the repo.
- Reuse what exists: paths.rs (Paths, safe_join, write_json), http.rs (shared client), error.rs (AppError),
  lib/api.ts wrappers, lib/stores.svelte.ts (app, showError, updateSettings), components/ui/* (after T1).
- Each new feature folder gets a README.md (5-15 lines: what, entry points, external APIs).
- Never mention or support any mod loader except Vanilla, Fabric, Quilt, Forge.
- No new dependency when a few lines do the job; if you add one, say why in the commit message.
- Before EVERY commit, these must pass (run from the folder named):
  launcher/: npx prettier --check src && npm run check
  launcher/src-tauri/: cargo fmt --check && cargo clippy -- -D warnings && cargo test
  client-mod/ (only if you touched it): ./gradlew buildAll   (needs Java 25)
- Small focused commits ending with "Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>". NEVER git push.
- Test your feature for real (see the ticket's "Done when"). Report: what you built, which files, what you tested
  and how, what you could not test and why. Do not claim untested things work.
```

## Prompt every reviewer gets
```
You are a code reviewer. Do NOT edit files or commit. Review `git diff main...<branch>` in <worktree path>
against the ticket below and docs/PLAN.md §0. Read the touched files fully, not only the diff.
Check: does it do everything the ticket asks; bugs and edge cases (empty lists, offline account, missing files,
network errors, Windows + Linux paths); security (zip-slip, path traversal, asset-protocol scope, tokens never logged
or sent to the UI); the maintainability rules (file/function size, names, doc comments, READMEs, i18n en+de, no
hard-coded strings, no magic values, no unwrap); UI uses the shared components and CSS variables and works in light
and dark theme; checks pass (run them). Return a list ranked most severe first: file:line, problem, concrete fix.
Say "LGTM" only if nothing important is left.
```

## Tickets

### T0: Remove minimap and waypoints (me)
- Delete `client-mod/.../feature/minimap/`, `feature/waypoints/`, `mixin/waypoints/`.
- First grep that nothing else uses `HudMixin`, `FovInvoker`, `HudCanvas` or `Game`; zoom has its own `FovMixin`.
- Remove their lines from `Modules.java` and `mcclient.mixins.json`, their lang keys (en/de), and the B/N keys.
- Update both READMEs (root + client-mod), then `buildAll`.
- Old configs with `minimap`/`waypoints` entries must still load: `Config` ignores unknown ids (verify).

### T1: Launcher design foundation (wave 1)
Goal: the website's Night Sky look, switchable palettes, and a set of shared components.
- `launcher/src/styles/palettes.json`: the 15 palettes with the `--s-*` values copied from `night.css` (top, mid, deep, floor, surface, surface-2, card, card-2, modal, modal-2, hi, text, muted, accent, accent-light, ink, ink-muted). This is the **only** palette source; Rust reads it later with `include_str!`.
- `launcher/src/styles/theme.css`: port of `night.css`'s variables:
  - light theme from `:root`, dark theme from `[data-theme=dark]`, and system via `prefers-color-scheme`
  - `--sky`, `--glass`, `--card-bg`, `--modal-bg`, `--hi`
  - `--accent` = palette accent unless the user picked a custom one
  - also the body sky gradient, optional faint star layer (CSS only), focus ring, scrollbars, reduced motion
- `launcher/src/lib/theme.ts`: `applyTheme(settings)` sets `data-theme`, writes the palette's `--s-*` vars on `:root` from palettes.json, and sets `--accent`. `App.svelte`'s `$effect` calls it in place of the current 3 lines.
- `settings.rs` + `types.ts`:
  - `theme` gets `System`, the new default.
  - New `style: String`, default `"night"`, validated against the palette names (unknown → `"night"`).
  - `accent: Option<String>` (None = match style). Old string values still load, using serde default/`deserialize_with`.
  - Unit test: an old settings file loads.
- `launcher/src/components/ui/`, one component each, styled after the website's `.btn`, `.btn.primary` (gradient, inset shadows, shine sweep, lift on hover), `.input`, `.card-box`, `.badge`, `.modal`, `.popover`, `.toast` and select styling:
  - Button (variants: default, primary, ghost, danger), IconButton (`aria-label` required), Card, Modal (focus trap, Esc closes), ConfirmDialog, Toggle, Select, TextField, Slider, Tabs, Badge, EmptyState, Spinner, Toast store with `toast(message, kind)`, ContextMenu (positioned at the cursor, closes on outside click/Esc).
  - `Icon.svelte` with inline SVG paths for the ~25 icons needed: home, boxes, compass, shirt, image, settings, play, plus, trash, pencil, folder, upload, download, refresh, check, x, server, more, search, user, chevron, external, copy, rotate, discord.
  - No icon dependency.
- `Sidebar.svelte` redesign: brand mark (glossy accent square like the website's `.logo-mark`) and app name in uppercase with letter spacing. Nav items with icons, active item highlighted with an accent tint, and the account switcher at the bottom.
- `Settings.svelte` Appearance card:
  - style picker grid of preview tiles like the website's `.st-styles`/`.st-style-preview` (mini sky + cards + accent bar per palette, selected ring)
  - theme select (system/light/dark)
  - accent row: "Match style" swatch + custom colour input
  - background image and language as now
  - All labels en+de, including the 15 palette names.
- Update `docs/ARCHITECTURE.md` (frontend section: styles/, components/ui/ and how to add a palette).
- **Done when:** checks pass, and screenshots of the running app show Settings + Home in night dark, onyx dark and aurora light (via `npm run tauri dev` + window screenshot). Switching a palette applies instantly and survives a restart.

### T2: Restyle existing pages (wave 2)
- Move Home, Instances, Browse, Content, Logs, AccountDialog, AccountSwitcher, InstanceDialog, OptionsDialog, LoaderPicker, VersionPicker and PlayButton onto `components/ui/*`.
- Delete the old `.card/.field/.button` classes from `app.css` once unused.
- Home = big play screen as in PLAN §6.2:
  - full-bleed background (user image or sky)
  - instance name + version, a large glossy PLAY button, instance dropdown
  - "Recently played" cards in website card style
- Instances page: grid of glass cards (loader badge, version, playtime, last played) with a hover lift, a right-click ContextMenu (Play, Edit, Duplicate, Open folder, Export (stub until T6), Delete with confirm) and a "+ New instance" dashed card.
- Browse: result cards in the website's card style.
- Keep all behaviour identical; this is a visual change only.
- **Done when:** every page screenshot looks consistent in two palettes and both themes, keyboard focus is visible everywhere, and nothing regressed (create instance, launch, browse, install a mod, toggle a mod, logs).

### T3: Skins (wave 2), NoRisk-style flow in our style
Backend `src-tauri/src/skins/` (README; `mod.rs` library, `mojang.rs` API calls, `commands/skins.rs`):
- Library: `DATA/skins/skins.json` `{skins:[{id, name, variant: "classic"|"slim", added_at}]}` and PNGs at `DATA/skins/<id>.png` (files, not base64 in JSON). Add `Paths::skins_dir()`.
- Add from:
  - a PNG file: validate PNG signature + 64×64 or 64×32 with the `png` crate or by reading the IHDR bytes (prefer IHDR, no dep)
  - a username: `api.mojang.com/users/profiles/minecraft/{name}` → `sessionserver.mojang.com/session/minecraft/profile/{uuid}` → decode the base64 `textures` → download the skin URL (force https); variant from `metadata.model == "slim"`
  - an https URL: download, max 1 MB, validate
- Name default: derived from username/file/url.
- Commands: `skins_list`, `skin_add_file`, `skin_add_username`, `skin_add_url`, `skin_update(id, name, variant)`, `skin_delete`, `skin_current(account_id)`, `skin_apply(account_id, skin_id)`, `skin_reset`, `capes_list`, `cape_select(cape_id | null)`.
- Mojang calls with a Bearer token from a new `auth::session::access_token(http, list, account)` that reuses the Microsoft refresh path; offline accounts return `AppError` "Skins need a Microsoft account".
  - Profile: `GET api.minecraftservices.com/minecraft/profile`.
  - Upload: `POST .../profile/skins` multipart `variant` + `file` (needs reqwest `multipart` feature).
  - Reset: `DELETE .../skins/active`.
  - Capes: `PUT/DELETE .../capes/active`.
- Tokens are never returned to the UI or logged.
- Tests: PNG validation (64×64 ok, 64×32 ok, 128×128 rejected, not a PNG rejected) and library add/update/delete in a temp dir.

Frontend `pages/Skins.svelte` + `components/skins/`:
- Dependency: `skinview3d` (MIT), for the 3D model.
- Layout as NoRisk:
  - **Left rail** card: big 3D preview of the selected (or current) skin (drag rotates, idle walk animation, slow auto-rotate that stops while dragging), a classic/slim segmented toggle, and a big glossy **APPLY** button whose label is Apply / Applying… / Applied.
  - Below the rail: the cape picker. A row of cape thumbnails (front part of the cape texture drawn into a small canvas) plus "No cape". Shown only for Microsoft accounts.
  - **Right:** a toolbar (search field filtering by name, 250 ms debounce; "+ Add skin" button), then a grid `repeat(auto-fill, minmax(150px, 1fr))`.
    - The first tile is a dashed "Add new skin" card (plus icon turns accent on hover).
    - Then one card per skin: a static front render (skinview3d rendered once to a data URL, cached in memory by id; flat face fallback if WebGL fails), name with ellipsis, a Classic/Slim badge, and an "Applied" badge with a check on the current skin.
    - Click selects (accent border + 12% accent tint). Hover shows edit/delete icon buttons top right.
    - Right-click opens a ContextMenu: Apply / Edit / Delete; delete asks ConfirmDialog.
    - While applying, the card shows a dim overlay with a Spinner.
    - Cards fade in staggered (off with reduced motion).
- **Add/Edit modal**: one input for "username, URL or file" with a Load button; an "or" divider; a dashed drop zone accepting **drag & drop** of a PNG or click-to-browse (dialog plugin). After loading, show a 3D preview, an editable name, a classic/slim toggle, and Save / Save & apply. Edit mode changes only name + variant.
- States:
  - offline/no account: EmptyState "Skins need a Microsoft account" (the library is still visible and editable, but Apply is disabled with that hint)
  - loading: Spinner
  - network error: inline alert with Retry
  - search with no match: "No skins match"
- Toasts for success/failure.
- **Done when:**
  - checks pass
  - library add (file, username e.g. "Notch", URL), edit, delete and search are tested in the running app with an offline account; screenshots taken
  - Apply/capes are tested only if a Microsoft account is available (MS_CLIENT_ID); otherwise mocked-request unit tests cover the request building, and this is stated as untested

### T4: Screenshots (wave 2), PLAN M8
- Backend `screenshots/`: `screenshots_list(instance_id?)` → `{path, instance_id, instance_name, created, width, height}` (newest first, size from PNG IHDR). Also `screenshot_delete` (to the OS trash via `trash`, already a dependency) and `screenshot_copy` (copy the image to the clipboard; use `tauri-plugin-clipboard-manager` image support).
- Asset protocol scope: add `$APPDATA/**/instances/*/minecraft/screenshots/**` plus the custom data dir at runtime via `app.asset_protocol_scope().allow_directory(...)`. Do not widen it to everything.
- Page `Screenshots.svelte`:
  - a masonry grid (CSS columns) with an instance filter Select
  - a lightbox Modal with ←/→ keys, Open, Copy, Show in folder and Delete (confirm)
  - EmptyState when there are none
- Also an instance-detail "Screenshots" entry: the same component filtered to that instance.
- **Done when:** the page lists screenshots from a test instance (put 3 PNGs in its screenshots folder) and lightbox navigation, copy and delete work.

### T5: Server list per instance (wave 2), PLAN M10
- Backend `servers/`: read and write `minecraft/servers.dat` with `fastnbt` (uncompressed NBT root `{servers:[{name, ip, icon?, acceptTextures?, hidden?}]}`), keeping unknown fields (`fastnbt::Value` passthrough).
- Commands: list / add / edit / delete / move.
- Optional ping (Server List Ping) for MOTD, players and latency with a 3 s timeout, run in parallel; it may be skipped if it is too large.
- **Quick join**: `instance_launch(id, join_server?)` adds `--quickPlayMultiplayer <ip>` for 1.20+ and `--server/--port` for older versions. Find the right spot in `launch/args.rs` and add a unit test.
- UI: instance "Servers" tab/page with rows (icon from base64, name, address, MOTD/ping), add/edit Modal, delete confirm, drag or up/down to reorder, and a Join button.
- Unit test: fixture `servers.dat` read → write → read equal, with an unknown field kept.
- **Done when:** a server added in the launcher shows in Minecraft's multiplayer list, and Join connects (test against a local vanilla server as before).

### T6: Import / export (wave 3), PLAN M7 exactly
- Follow the M7 section of `docs/PLAN.md` exactly: own zip, `.mrpack` export, import of own zip, mrpack, CurseForge `manifest.json` and Prism `mmc-pack.json`.
- Zip-slip protection uses `paths::safe_join`. An unsupported loader is rejected with "Unsupported mod loader".
- Progress goes through the existing task/progress events (look at how install reports progress).
- UI:
  - "Import" button on Instances plus drag & drop of a .zip/.mrpack onto the window
  - Export in the instance ContextMenu: Modal with a format choice, a folder checkbox tree (logs/crash-reports/natives excluded by default, saves optional) and for mrpack a version field
  - CurseForge files without a download URL are listed with manual links
- Unit tests: mrpack export → import round-trip; a zip-slip entry is rejected.
- **Done when:** a Fabric instance exported as mrpack and re-imported launches with the same mods, and a real Modrinth modpack (e.g. a small Fabric pack .mrpack) imports and launches.

### T7: Discord Rich Presence + auto-updater (wave 3), PLAN M11
- Discord:
  - `discord/` module using `discord-rich-presence` crate, active only if `option_env!("DISCORD_APP_ID")` and the setting `discord_rpc` (default true) are set
  - shows "In launcher"; while a game runs it shows the instance name, `"<mc> · <loader>"` and the start time, and returns to "In launcher" when the game ends
  - hook into the existing running-games tracking (`state.rs` Running)
  - silently retries when Discord is not running
  - the Settings toggle is disabled with a hint if no app id is set
- Updater:
  - `tauri-plugin-updater` with endpoint `https://github.com/IanFengris/Mc-Client/releases/latest/download/latest.json`
  - generate the key pair with `npm run tauri signer generate -- -w %USERPROFILE%\.tauri\mcclient.key`, OUTSIDE the repo, and put only the public key in tauri.conf.json
  - check on startup when `auto_update` (default true) is on; show a banner "Update available → Restart"
  - no network/404 → silent
  - README documents `TAURI_SIGNING_PRIVATE_KEY` and where the key file is
- **Done when:** checks pass, the app starts without Discord running and with no release existing (no error shown), and the Settings toggles save. A live Discord test is done only if a DISCORD_APP_ID is available; otherwise it is reported untested.

### T8: Rust instances via Horizon (wave 3), PLAN M12
- First read Horizon's `docs/launcher-commands.md`, `launcher-preparation.md`, `launcher-data-location.md` and the install docs, plus the release assets (`launcher@x.y.z`: `horizon-launcher-windows-x64.zip`, `horizon-launcher-linux-x86_64.tar.gz`, `SHA256SUMS`). Find out whether the game can be started directly with a game dir and account, or only through Horizon's launcher.
- Backend `horizon/`:
  - Horizon's game version is 26.3 (one named constant)
  - download and verify (SHA256SUMS) the latest launcher release for the OS into `DATA/horizon/<tag>/`, extract it, and start it
  - if direct game start with our account and the installed vanilla 26.3 files is supported, do that and install vanilla 26.3 with the existing M4 code first; otherwise start Horizon's launcher and say so in the UI and README
  - stdout goes into the existing log view
- Instance creation: kind "Rust" offers only 26.3, with the §0 banner text.
- A Rust instance hides the Mods/Loader/content tabs and shows the banner, the Horizon version and an "Update Horizon" button.
- **Done when:** creating a Rust instance downloads and starts Horizon (or its launcher) on Windows, and the limitation is documented.

### T9: In-game styled UI (wave 1, Java; launcher part in wave 4 by me)
Mod side (`client-mod/`):
- `gui/theme/Theme.java`: colours as ARGB ints (background, surface, card, card-hover, text, muted, accent, accent-text, hi, danger).
  - Loaded from `config/mcclient-theme.json` (written by the launcher) each time a mod screen opens; missing or broken file → Night palette defaults.
  - Format: `{"style":"night","colors":{"surface":"#0d2147",...}}`.
- `gui/widget/`, our own widgets extending `AbstractWidget` (or what the version uses; put version differences in `Platform`/Stonecutter comments):
  - `StyledButton` (rounded via corner-trimmed fills, accent gradient look for primary, hover brighten + 120 ms ease)
  - `ToggleSwitch` (pill, animated knob, accent when on)
  - `StyledSlider` (replaces NumberSlider; track + accent fill + knob + value text)
  - `KeyField` (replaces keyButton)
  - `Panel` drawing (glass panel = surface colour with alpha + 1px hi-tinted border)
  - All keyboard accessible (Tab/Enter/Space/arrows), narrated text kept.
- `ModuleGridScreen` redesign:
  - a dimmed background, then a centered glass panel with an uppercase letter-spaced title
  - a grid of module **cards**: name, a one-line description (new lang key `mcclient.module.<id>.description`), a ToggleSwitch, and a gear icon if the module has settings
  - card hover tint; menu key field and Done at the bottom
  - no vanilla `Button` anywhere
- `ModuleSettingsScreen`: the same panel with rows (label left, widget right) and a Reset button.
- Reconnect: the buttons the mixin adds to the vanilla disconnect screen become `StyledButton`s.
- Performance: no allocations per frame in render, and the theme is read only when a screen opens.
- **Done when:** `buildAll` is green and screenshots (`tools/window.ps1 -Shot`, menu opened with `-Real` RShift on <26.3, or a test hook) show the new menu and a settings screen on **1.21, 1.21.5, 1.21.8, 1.21.11, 26.1, 26.4.1**, in two different palettes (write the theme file by hand). Every module still toggles, sliders/keys still save to config, and the reconnect buttons show after a refused connection.

Launcher part (me, wave 4):
- `client_mod.rs` gets `write_theme(instance_minecraft_dir, settings)`. It takes the dark variant of the chosen palette from `include_str!("../../src/styles/palettes.json")`, applies the custom accent override, and writes `minecraft/config/mcclient-theme.json` just before launch when the client mod is on.
- Unit test: the theme file contains the accent of the chosen palette.

## Final step (me)
- Update `README.md` status, `docs/PLAN.md` (mark milestones done; drop minimap/waypoints from §8), `docs/ARCHITECTURE.md` and `client-mod/README.md`.
- Commit. No push.
- Final message to the user:
  - what was built and tested
  - what is untested (Microsoft-only paths, Discord without app id, Linux)
  - where the updater private key is

## Verification (run on `main` after every merge, all of it at the end)
- `launcher/`: `npx prettier --check src && npm run check`
- `launcher/src-tauri/`: `cargo fmt --check && cargo clippy -- -D warnings && cargo test`
- `client-mod/`: `./gradlew buildAll` → 19 jars
- Running the app with `npm run tauri dev`, take window screenshots of every page in night/dark, aurora/light and onyx/dark. Click through:
  - create instance, launch Fabric 1.21.4 with the client mod
  - in game, the menu shows in the launcher's palette
  - skins library add/edit/delete
  - screenshots gallery
  - server add + Join to a local server
  - export/import mrpack round trip
  - Rust instance creation starts Horizon
- Launch logs show no mixin errors, and the user's existing instance 00e19086-… is untouched.
