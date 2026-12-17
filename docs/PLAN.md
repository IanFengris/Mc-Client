# Plan: Rust Minecraft launcher + in-game client mod

## 0. Context
The user wants their own Minecraft launcher. It has Prism Launcher's features and a better UI, the launcher itself is written in Rust, and it adds NoRisk-style in-game features (Right-Shift menu, zoom, minimap, ...).

Repo: `c:\Users\vince\OneDrive\Desktop\Plugins-Coding\Eigener Client` (git, **SHA-256** object format, branch `main`, remote `origin = git@github.com:IanFengris/Mc-Client.git`). It currently contains only `.gitignore`.

Prism is C++/Qt, so this is a **rewrite with matching features**, not a code fork. We copy no code from Prism or NoRisk, only ideas.

### Hard rules for the implementer (read first)
1. Write **everything in English**: code, comments, UI strings, commit messages. The UI also ships a German translation file.
2. **Commit after every milestone** (and after any larger sub-step) with a clear message ending with the `Co-Authored-By` line. **Never run `git push`.**
3. Supported mod loaders are exactly **Vanilla, Fabric, Quilt, Forge**. Do not add, mention or prepare for any other loader. If an imported modpack requests another loader, show "Unsupported mod loader" and abort.
4. Target OSes are **Windows x64 and Linux x64**. macOS is out of scope.
5. The app name is a placeholder: `APP_NAME = "McClient"` in `src-tauri/src/app.rs`, `productName` in `tauri.conf.json`, and `appName` in `src/lib/app.ts`. Never hard-code the name anywhere else.
6. **Never commit secrets.** The Microsoft client ID, CurseForge API key and Discord app ID are read at **build time** with `option_env!("MS_CLIENT_ID")`, `option_env!("CURSEFORGE_API_KEY")` and `option_env!("DISCORD_APP_ID")`. When a key is missing, that feature is disabled in the UI with a hint and nothing crashes.
7. Do not use the Minecraft logo or Mojang branding. Text like "for Minecraft: Java Edition" is fine.
8. Keep it simple: no abstraction layers nobody asked for, and no database. Data is stored as **JSON files**.
9. Every milestone ends with its **"Done when"** checklist passing.
10. **Maintainable by a normal person.** Someone with average Rust/Svelte/Java skills must be able to find, read and change any feature without asking you. Concretely:
    - **One feature = one folder/module.** Follow the layout in §1 exactly. A new file only goes where its feature lives, and there are no `utils`/`misc`/`helpers` dumping grounds (shared code goes in a clearly named module such as `http.rs` or `paths.rs`).
    - **Small units.** Aim for files under ~300 lines and functions under ~50 lines. Split by responsibility when they get bigger.
    - **Clear names** over clever code: `download_libraries()`, not `dl_libs()`. No single-letter variables except loop indexes.
    - **Doc comments** (`///` in Rust, `/** */` in TS/Java) on every public function, struct and command: one or two lines on what it does. Inline comments only explain *why*.
    - **Each feature folder gets a `README.md`** (5–15 lines): what it does, entry points, which external APIs it calls.
    - **No magic values**: URLs, API IDs and limits go in named constants at the top of the module that uses them.
    - **Errors are readable**: every `AppError` message tells the user what happened and what to do next. Never call `unwrap()`/`expect()` outside tests.
    - **Formatting and lint**: `cargo fmt` + `cargo clippy -- -D warnings`, `prettier` + `svelte-check`, and the Gradle `spotless` plugin (google-java-format) must pass before every commit.
    - **Commits are small and focused**, one logical change each, with a message that says what and why.
    - **Root `docs/ARCHITECTURE.md`** (written in M1, updated each milestone): a diagram of launcher ↔ backend ↔ game ↔ client mod, the data folder layout (§3), how to add a new command, a new page and a new in-game module (step-by-step recipes).

### Two instance kinds
- **Java instance**: the real Java Minecraft, **all versions** in Mojang's manifest, with loader Vanilla/Fabric/Quilt/Forge. All Java mods, shaders and resource packs work.
- **Rust instance**: runs **Horizon** (`github.com/horizon-rust/horizon`, LGPL-3.0, an existing Rust rewrite of Minecraft). We only download and launch it and never write our own game reimplementation. The UI must show this banner on every Rust instance:
  > "Rust instances run Horizon, a Rust rewrite of Minecraft. Java mods, Fabric/Quilt/Forge and Java shader mods do NOT work here. Horizon currently supports only Minecraft 26.3 and needs your own copy of Minecraft: Java Edition."

---

## 1. Repository layout (final state)
```
/
  .gitignore            (extend: node_modules/, dist/, .gradle/, build/, run/, *.log, src-tauri/gen/)
  LICENSE               (GPL-3.0 full text)
  README.md             (what it is, build steps, required env vars, "not affiliated with Mojang/Microsoft/Prism")
  launcher/
    package.json
    vite.config.ts
    svelte.config.js
    tsconfig.json
    index.html
    src/                (Svelte 5 frontend, see §6)
    src-tauri/
      Cargo.toml
      build.rs
      tauri.conf.json
      capabilities/default.json
      resources/client-mod/      (built client-mod jars + index.json, see §8.9)
      src/
        main.rs                  (calls lib::run())
        lib.rs                   (tauri::Builder, plugins, register all commands, manage AppState)
        app.rs                   (APP_NAME, APP_VERSION, keys via option_env!)
        error.rs                 (AppError enum, impl Serialize so commands can return it)
        paths.rs                 (all filesystem paths in one place)
        state.rs                 (AppState: settings, accounts, running processes, http client)
        settings.rs
        http.rs                  (shared reqwest client + download helper with sha1 check & retries)
        auth/{mod.rs, microsoft.rs, offline.rs, store.rs}
        meta/{mod.rs, mojang.rs, rules.rs, fabric.rs, quilt.rs, forge.rs, java_runtime.rs}
        instance/{mod.rs, model.rs, create.rs, export.rs, import.rs, mods_list.rs}
        launch/{mod.rs, install.rs, classpath.rs, args.rs, natives.rs, process.rs, log_parser.rs}
        content/{mod.rs, modrinth.rs, curseforge.rs, murmur2.rs, filter.rs, install.rs, updates.rs, presets.rs}
        servers.rs               (servers.dat)
        skins.rs
        screenshots.rs
        discord.rs
        horizon.rs
        client_mod.rs
        commands/{mod.rs, accounts.rs, instances.rs, launch.rs, content.rs, skins.rs, servers.rs, screenshots.rs, settings.rs, horizon.rs}
  client-mod/
    build.gradle, settings.gradle, gradle.properties, gradle/wrapper/...
    src/main/java/<pkg>/...      (see §8)
    src/main/resources/{fabric.mod.json, <modid>.mixins.json, assets/<modid>/lang/en_us.json, de_de.json, textures/...}
```

---

## 2. Tech stack (exact)
**Rust backend** (`launcher/src-tauri/Cargo.toml`, edition 2021, stable Rust):
- `tauri = "2"` plus plugins `tauri-plugin-dialog`, `tauri-plugin-opener`, `tauri-plugin-updater`, `tauri-plugin-process`
- `tokio = { features = ["full"] }`, `futures`
- `reqwest = { default-features = false, features = ["rustls-tls", "json", "stream", "multipart"] }`
- `serde`, `serde_json`, `thiserror`
- `sha1`, `sha2`, `md-5`, `hex`, `uuid = { features = ["v3","v4","serde"] }`
- `zip`, `quick-xml` (Forge maven metadata, log4j XML), `fastnbt` (servers.dat)
- `keyring` (OS credential store), `directories` (app-data dir), `sysinfo` (total RAM)
- `discord-rich-presence`, `chrono`, `regex`, `tracing` + `tracing-subscriber` (launcher log file)

**Frontend** (`launcher/package.json`): `svelte@5`, `vite`, `@sveltejs/vite-plugin-svelte`, `typescript`, `svelte-check`, `tailwindcss@4` + `@tailwindcss/vite`, `@tauri-apps/api@2`, `@tauri-apps/plugin-dialog`, `@tauri-apps/plugin-opener`, `@tauri-apps/plugin-updater`, `@tauri-apps/plugin-process`, `skinview3d`. Use no router library: a `currentPage` store is enough. Use no i18n library: a ~20-line `t()` store (see §6.3).

**Client mod**: Java 21, Gradle with **Fabric Loom**, **Mojang official mappings** (`loom.officialMojangMappings()`), Fabric API bundled with jar-in-jar (`include`). Look up the current versions at `https://fabricmc.net/develop/` when you start.

---

## 3. Data on disk
Root `DATA` = `directories::ProjectDirs::from("", "", APP_NAME).data_dir()` (Windows `%APPDATA%\McClient\data`, Linux `~/.local/share/mcclient`). The user can change it in settings. The chosen path is stored in a tiny `bootstrap.json` in the default location.

```
DATA/
  settings.json
  accounts.json              (no tokens! tokens live in the OS keyring)
  launcher.log
  cache/                     (http JSON cache: version manifests, loader lists; TTL 1h)
  meta/versions/<id>/<id>.json, <id>.jar      (vanilla + merged loader version JSONs)
  libraries/<maven path>                       (shared, like the official launcher)
  assets/indexes/<id>.json, assets/objects/<2 hex>/<hash>, assets/virtual/legacy/...
  java/<component>/...                         (Mojang Java runtimes)
  horizon/<release-tag>/...
  instances/<instance-id>/
    instance.json
    icon.png                 (optional)
    natives/                 (extracted fresh on every launch)
    minecraft/               (= game directory: mods/, resourcepacks/, shaderpacks/, saves/,
                              screenshots/, logs/, crash-reports/, config/, options.txt, servers.dat)
    minecraft/.launcher/content.json   (metadata of content installed via the browser, see §5.7)
```
`paths.rs` holds one function per path (`fn instance_dir(id) -> PathBuf` etc.). No other module builds paths by hand.

### 3.1 `settings.json`
```json
{ "language": "en", "theme": "dark", "accent": "#7c5cff", "background_image": null,
  "data_dir": null, "default_min_mem_mb": 512, "default_max_mem_mb": 4096,
  "default_jvm_args": [], "max_concurrent_downloads": 16,
  "close_on_launch": false, "discord_rpc": true, "auto_update": true,
  "selected_account": null, "selected_instance": null }
```
Load it with `#[serde(default)]` on every field so old files keep working.

### 3.2 `instance.json`
```json
{ "id": "uuid-v4", "name": "My 1.21 Fabric", "kind": "java",
  "mc_version": "1.21.4", "loader": { "type": "fabric", "version": "0.16.10" },
  "memory": { "min_mb": null, "max_mb": null },
  "java": { "path": null, "extra_jvm_args": [] },
  "launch": { "command_override": null, "wrapper": null, "env": {}, "extra_game_args": [] },
  "window": { "width": 854, "height": 480, "fullscreen": false },
  "client_mod_enabled": true,
  "group": null, "icon": null,
  "created_at": "RFC3339", "last_played": null, "playtime_secs": 0 }
```
`kind` is `"java"` or `"rust"`. `loader.type` is `"vanilla" | "fabric" | "quilt" | "forge"`. `null` memory/java fields fall back to the settings defaults.

### 3.3 `accounts.json`
```json
{ "accounts": [ { "id": "uuid-of-profile", "kind": "microsoft"|"offline", "name": "Steve",
                  "skin_url": null, "added_at": "..." } ] }
```
Keyring entry for each Microsoft account: service `APP_NAME`, user `<profile uuid>`. The secret is JSON `{ "ms_refresh_token", "mc_access_token", "mc_expires_at", "xuid" }`.

---

## 4. Backend patterns (use them everywhere)
- **Commands**: `#[tauri::command] async fn x(state: State<'_, AppState>, ...) -> Result<T, AppError>`. `AppError` is a `thiserror` enum that serializes as `{ "code": "...", "message": "..." }`.
- **Progress**: long tasks emit `app.emit("task://progress", TaskProgress { task_id, title, done, total, message })` and finally `task://done { task_id, error: Option<String> }`. The frontend shows one global task list (bottom-right).
- **Downloads**: one helper, `http::download_all(items: Vec<DownloadItem{url, path, sha1: Option<String>, size}>, progress)`:
  - skip a file if it exists and its sha1 matches;
  - download to `path.tmp`, verify sha1, then rename;
  - 3 retries with backoff of 1s, 2s and 4s;
  - concurrency = `settings.max_concurrent_downloads` via `futures::stream::iter(...).buffer_unordered(n)`.
- **HTTP**: one shared `reqwest::Client` with `User-Agent: "<APP_NAME>/<version>"`. Modrinth requires a unique UA; this is it.
- **JSON cache**: `http::get_json_cached(url, ttl)` stores responses in `DATA/cache/<sha1(url)>.json`.

---

## 5. Launcher features, as milestones
Implement them **in this order**. Each milestone is one or more commits.

### M1: Scaffold
1. Create the Tauri 2 + Svelte 5 + TS app in `launcher/` (`npm create tauri-app@latest`, template Svelte TS). Replace the demo content.
2. Add Tailwind v4 via `@tailwindcss/vite`.
3. Write `app.rs`, `error.rs`, `paths.rs`, `settings.rs`, `state.rs` and `http.rs` as described above. Add commands `get_settings`, `save_settings` and `get_system_info` (total RAM in MB via `sysinfo`, OS name).
4. Build the frontend shell from §6: sidebar, empty pages, theme, i18n (`en.json`, `de.json`) and the settings page with language/theme/accent/data-dir/default memory.
5. Extend `.gitignore` and add `LICENSE` and `README.md`.

**Done when:** `npm run tauri dev` opens the window, switching the language between English and German changes all visible text, the theme switch works, settings survive a restart, and `cargo test` passes.

### M2: Accounts (Microsoft + offline)
**Microsoft device-code flow** (`auth/microsoft.rs`), each step a plain HTTPS call:
1. `POST https://login.microsoftonline.com/consumers/oauth2/v2.0/devicecode` (form: `client_id`, `scope=XboxLive.signin offline_access`). This returns `user_code`, `device_code`, `verification_uri`, `interval` and `expires_in`. The UI shows the code with a "Copy & open browser" button.
2. Poll `POST https://login.microsoftonline.com/consumers/oauth2/v2.0/token` (form: `grant_type=urn:ietf:params:oauth:grant-type:device_code`, `client_id`, `device_code`) every `interval` seconds. Handle `authorization_pending`, `slow_down` (+5s), `expired_token` and `authorization_declined`. The result has `access_token` and `refresh_token`.
3. Xbox Live: `POST https://user.auth.xboxlive.com/user/authenticate` with JSON `{"Properties":{"AuthMethod":"RPS","SiteName":"user.auth.xboxlive.com","RpsTicket":"d=<ms access_token>"},"RelyingParty":"http://auth.xboxlive.com","TokenType":"JWT"}`. Take `Token` and `DisplayClaims.xui[0].uhs`.
4. XSTS: `POST https://xsts.auth.xboxlive.com/xsts/authorize` with JSON `{"Properties":{"SandboxId":"RETAIL","UserTokens":["<xbl token>"]},"RelyingParty":"rp://api.minecraftservices.com/","TokenType":"JWT"}`. A 401 response carries `XErr`: `2148916233` means no Xbox account, `2148916238` means child account (needs a family group). Show friendly messages.
5. `POST https://api.minecraftservices.com/authentication/login_with_xbox` with `{"identityToken":"XBL3.0 x=<uhs>;<xsts token>"}`. This returns `access_token` and `expires_in`.
6. `GET https://api.minecraftservices.com/entitlements/mcstore` (Bearer). If `items` is empty, show "This account doesn't own Minecraft".
7. `GET https://api.minecraftservices.com/minecraft/profile` (Bearer). This returns `id`, `name`, `skins[]` and `capes[]`. A 404 means no profile/username yet.
8. **Refresh** before every launch when `mc_expires_at < now + 5 min`: token endpoint with `grant_type=refresh_token`, then repeat steps 3–5. On refresh failure, mark the account "needs login" and let the user re-login.

**Offline accounts** (`auth/offline.rs`): enter a name (3–16 chars, `[A-Za-z0-9_]`). The UUID is a v3 name-based UUID of `"OfflinePlayer:" + name`: md5, then set the version to 3 and the variant bits. It must equal Java's `UUID.nameUUIDFromBytes`, so write a unit test with a known value computed once in Java/online. Access token `"0"`, user type `"legacy"`.

**Commands**: `accounts_list`, `account_login_microsoft_start` (returns the code info and keeps polling in the background, emitting `auth://done`), `account_add_offline(name)`, `account_select(id)`, `account_remove(id)` (also deletes the keyring entry).

**UI**: an account switcher in the top-right of the sidebar with an avatar (`https://mc-heads.net/avatar/<uuid>/32`, fallback Steve). Clicking an account switches to it in one click. A trash icon asks for confirmation before removing.

**Done when:** you can add 2 offline accounts plus 1 Microsoft account (if `MS_CLIENT_ID` is set), switch between them, remove one, and restart the launcher with the state kept. Unit test: offline UUID.

> The user must register an Azure app (Entra ID, "Personal Microsoft accounts only", "Allow public client flows" = Yes) and request Minecraft API access through Mojang's form. Until that is approved, step 5 fails and the UI shows "Microsoft login not yet approved for this client ID". Offline accounts work meanwhile.

### M3: Versions + instances
**Mojang meta** (`meta/mojang.rs`):
- Manifest: `GET https://piston-meta.mojang.com/mc/game/version_manifest_v2.json` (cached 1h). It has `versions[] {id, type: release|snapshot|old_beta|old_alpha, url, sha1, releaseTime}`.
- Version JSON: download from `url` to `meta/versions/<id>/<id>.json` and check its sha1.

**Loader meta**:
- Fabric: versions `GET https://meta.fabricmc.net/v2/versions/loader/<mc>`; profile `GET https://meta.fabricmc.net/v2/versions/loader/<mc>/<loader>/profile/json`.
- Quilt: `GET https://meta.quiltmc.org/v3/versions/loader/<mc>` and `.../loader/<mc>/<loader>/profile/json`.
- Forge: `GET https://maven.minecraftforge.net/net/minecraftforge/forge/maven-metadata.xml`. Parse `<version>` entries with quick-xml and keep the ones starting with `"<mc>-"`. Mark recommended/latest from `GET https://files.minecraftforge.net/net/minecraftforge/forge/promotions_slim.json` (keys `"<mc>-recommended"`, `"<mc>-latest"`). Support Forge for **1.7.10 and newer**; for older versions show "Forge not supported for this version".
- A loader dropdown only lists loaders that have builds for the chosen MC version.

**Instances** (`instance/*`): commands `instances_list`, `instance_create({name, kind, mc_version, loader})`, `instance_update(id, patch)`, `instance_clone(id, new_name)`, `instance_delete(id)` (confirm in the UI; move to the OS trash if easy, otherwise delete), `instance_open_folder(id)`, and `instance_change_version(id, mc_version, loader)`. The last one warns that mods may break and offers "Check mods for updates" (M6).

**UI**: a "New instance" dialog with name, kind (Java / Rust), version list (filter checkboxes: releases, snapshots, old beta/alpha; search box) and loader + loader version. Instances page: card grid with icon, name, version, loader badge and last played; right-click menu (Play, Edit, Open folder, Clone, Export, Delete).

**Done when:** you can create Vanilla 1.21.x, Fabric, Quilt and Forge instances, and old versions like 1.8.9 appear in the list. Rename/clone/delete work and data shows up in `instances/<id>/instance.json`.

### M4: Install + launch (the core)
**Install** (`launch/install.rs`), run before each launch (fast when everything is present):
1. **Resolve the version JSON**:
   - Vanilla: Mojang JSON.
   - Fabric/Quilt: the loader profile JSON has `inheritsFrom: <mc>`. Merge it: the child's `mainClass` wins, `libraries` = child + parent, `arguments.game/jvm` = parent + child.
   - Forge: see the **Forge installer** steps below. Its version JSON also uses `inheritsFrom`.
2. **Rules** (`meta/rules.rs`): a library or argument with `rules` is allowed only if the **last matching rule** says `allow`. Without rules it's allowed. A rule matches when its `os.name` (`windows` / `linux` / `osx`), `os.arch` (`x86`) and `os.version` (regex) all match, and its `features` match. Our features: `is_demo_user=false`, `has_custom_resolution=true` (if a window size is set), `has_quick_plays_support=false`, `is_quick_play_multiplayer` = true only for a server quick-join. All other features are false. Unit tests for this module are mandatory.
3. **Libraries**: for each allowed library:
   - with `downloads.artifact`, download it to `libraries/<path>` with sha1;
   - with only a Maven `name` (+ optional `url`, Fabric style), build the path `group/as/dirs/artifact/version/artifact-version[-classifier].jar` and download it from `url` (default `https://libraries.minecraft.net/`).
   - **Old natives**: a library with `natives.{windows|linux}` (value may contain `${arch}` → `64`) uses `downloads.classifiers[<that>]`. Mark it "extract", honouring `extract.exclude` (e.g. `META-INF/`).
   - **New natives** (names ending in `:natives-windows` / `:natives-linux`): handled by the rules; they just go on the classpath and are also extracted.
4. **Client jar**: `downloads.client` → `meta/versions/<id>/<id>.jar`.
5. **Assets**:
   - `assetIndex` → `assets/indexes/<id>.json`; for each object, download `https://resources.download.minecraft.net/<hash[0..2]>/<hash>` → `assets/objects/<hash[0..2]>/<hash>`.
   - If the index has `"virtual": true`, also copy to `assets/virtual/legacy/<name>`.
   - If it has `"map_to_resources": true` (very old versions), copy to `<game dir>/resources/<name>`.
6. **Logging config**: `logging.client.file` → `assets/log_configs/<id>`. Its `argument` (`-Dlog4j.configurationFile=${path}`) is added to the JVM args. This is the Log4Shell fix for old versions.
7. **Java runtime** (`meta/java_runtime.rs`):
   - Get `javaVersion.component` (default `jre-legacy`) from the version JSON.
   - `GET https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json`, then pick `windows-x64` or `linux` → `[component][0].manifest.url`.
   - That manifest lists `files{ path: {type: file|directory|link, downloads.raw{url, sha1}, executable} }`. Download each file to `java/<component>/<path>`. On Linux, set the executable bit and create symlinks.
   - The Java binary is `java/<component>/bin/javaw.exe` on Windows (`java.exe` when a console is needed) and `bin/java` on Linux.
   - A user-set `instance.java.path` overrides this.
8. **Natives**: wipe `instances/<id>/natives/` and extract every "extract" library (and the new-style `natives-*` jars: their `.dll`/`.so` files) into it.
9. **Client mod injection**: see §8.9.

**Forge installer** (`meta/forge.rs`, run once per Forge version, result cached in `meta/versions/<mc>-forge-<v>/`):
1. Download `https://maven.minecraftforge.net/net/minecraftforge/forge/<v>/forge-<v>-installer.jar`. `<v>` = `<mc>-<forge>`. A few old 1.7.10 builds have a suffix `-<mc>` and are listed like that in maven-metadata.
2. Open it as a zip and read `install_profile.json`.
   - **Old format** (it has `versionInfo`, roughly 1.7.10–1.12.2): `versionInfo` *is* the version JSON. `install.filePath` names the universal jar inside the installer; extract it to `libraries/<path of install.path maven coord>`.
   - **New format** (1.13+, has `processors`): the version JSON is the file `version.json` inside the installer. Then:
     a. Download all `install_profile.libraries` (they have `downloads.artifact`, some with empty `url`, meaning "it's inside the installer at `maven/<path>`, extract it").
     b. Build a `data` map: for each `data.<KEY>.client` value, a `[maven coord]` becomes the absolute library path, a `'literal'` gets its quotes stripped, and a value starting with `/` means "extract that file from the installer to a temp dir and use that path". Add `MINECRAFT_JAR` (vanilla client jar path), `SIDE=client`, `ROOT` (temp dir), `INSTALLER` (installer path), `LIBRARY_DIR` and `MINECRAFT_VERSION`.
     c. For each processor whose `sides` is missing or contains `"client"`: classpath = processor `jar` + its `classpath` entries (all maven coords → library paths). Main class = `Main-Class` from the processor jar's `META-INF/MANIFEST.MF`. Args = `args` with `{KEY}` replaced from the data map and `[coord]` replaced by its library path. Run `java -cp <cp> <main> <args>` with the Java runtime for that MC version. A non-zero exit fails the install and shows the processor output.
     d. If a processor has `outputs`, skip it when all output files already exist with the given sha1.
3. Save the resulting version JSON (with `inheritsFrom`) and merge it like Fabric. Forge 1.17+ JVM args use `${library_directory}`, `${classpath_separator}` and `${version_name}`; support them in §args.

**Arguments** (`launch/args.rs`):
- New format: `arguments.jvm` + `arguments.game` (strings or `{rules, value}` objects).
- Old format (< 1.13): `minecraftArguments` (split on spaces). JVM args are then the defaults `-Djava.library.path=${natives_directory} -cp ${classpath}`.
- Final command:
  `<java> -Xms<min>M -Xmx<max>M <logging arg> <extra_jvm_args> <jvm args> <mainClass> <game args> [--width W --height H | --fullscreen] <extra_game_args>`
- Placeholders to replace: `${auth_player_name} ${version_name} ${game_directory} ${assets_root} ${game_assets} ${assets_index_name} ${auth_uuid} ${auth_access_token} ${auth_session} ${auth_xuid} ${clientid} ${user_type} ${user_properties}` (→ `{}`), `${version_type} ${natives_directory} ${launcher_name} ${launcher_version} ${classpath} ${classpath_separator} ${library_directory} ${resolution_width} ${resolution_height} ${quickPlayMultiplayer} ${path}`.
- Classpath: all allowed libraries (deduplicate by `group:artifact[:classifier]`, the child version wins) + client jar last. Separator `;` on Windows, `:` on Linux.
- Quick-join a server: 1.20+ uses `--quickPlayMultiplayer host:port`; older versions use `--server host --port port`.
- **Command override**: the Edit Instance → Launch tab shows the generated command (one argument per line, access token shown as `***`). The user can enable "Custom command" and edit it. Placeholders stay usable there and are substituted at launch. An optional `wrapper` (e.g. `prime-run`) is prepended, and `env` vars are added to the process.
- Unit tests: argument building for one new-format and one old-format JSON fixture (put real JSONs in `src-tauri/tests/fixtures/`).

**Process** (`launch/process.rs`):
- Spawn with `tokio::process::Command` in the game dir. Pipe stdout/stderr. On Windows set `CREATE_NO_WINDOW`.
- Keep a `RunningGame { instance_id, pid, account_id, started_at }` in `AppState.running`. **Multiple games can run at the same time, also with the same account.** The same *instance* can't run twice (world locks), so its Play button becomes "Stop" (kill).
- If another running game uses the same account, show this toast once: "Both games use the same account: you can't join the same server with both."
- On exit, add the playtime to `instance.json`. If the exit code is non-zero, find the newest file in `crash-reports/` and open the log view with a "Crash" tab.
- `close_on_launch`: hide the window while the game runs and show it again on exit.

**Logs** (`launch/log_parser.rs`): with Mojang's logging config, stdout contains log4j XML (`<log4j:Event logger=".." level="INFO" thread=".." timestamp=".."><log4j:Message><![CDATA[...]]></log4j:Message></log4j:Event>`). Parse it incrementally with quick-xml into `LogLine { time, level, thread, text }`. Plain lines that aren't XML pass through as `INFO`. Emit them as `game://log { instance_id, lines: [...] }`, batched every 100 ms. Also append them to `instances/<id>/minecraft/logs/launcher-latest.log`.

**UI**: Play button (Home + instance card); progress shown during install; log page per instance (virtualized list, level filter, search, auto-scroll toggle, copy, "Open logs folder", "Upload to mclo.gs" is optional and can be skipped).

**Done when:** Vanilla 1.21.x, 1.8.9 and 1.12.2, Fabric 1.21.x, Quilt 1.21.x, and Forge 1.20.1 + 1.12.2 all reach the title screen. Two instances run at the same time with the same account. Logs stream live, a custom command works, and the memory settings show up in the process args.

### M5: Content browser (Modrinth + CurseForge)
**Modrinth** (`content/modrinth.rs`, base `https://api.modrinth.com/v2`, no key):
- Search: `GET /search?query=..&index=relevance|downloads|newest|updated&offset=..&limit=20&facets=<json>`. `facets` is AND across the outer array and OR within an inner array, e.g. `[["project_type:mod"],["versions:1.21.4"],["categories:fabric"],["categories:optimization"]]`.
- Project types: `mod`, `modpack`, `resourcepack`, `shader`, `datapack`. Check the exact facet for data packs against the live API (`GET /tag/project_type`). Categories come from `GET /tag/category` (filter by `project_type`, show with icons).
- Versions: `GET /project/<id>/version?loaders=["fabric"]&game_versions=["1.21.4"]`. Each version has `files[] {url, filename, hashes.sha1, hashes.sha512, primary}` and `dependencies[] {project_id, version_id, dependency_type: required|optional|incompatible|embedded}`.
- Update check: `POST /version_files/update` with `{ "hashes": [...sha1], "algorithm": "sha1", "loaders": [...], "game_versions": ["<mc>"] }`.
- Identify unknown jars: `POST /version_files` with `{ "hashes": [...], "algorithm": "sha1" }`.

**CurseForge** (`content/curseforge.rs`, base `https://api.curseforge.com`, header `x-api-key: <CURSEFORGE_API_KEY>`, Minecraft `gameId=432`):
- Search: `GET /v1/mods/search?gameId=432&classId=<c>&searchFilter=..&gameVersion=<mc>&modLoaderType=<l>&categoryId=..&sortField=2&sortOrder=desc&index=..&pageSize=20`.
- classId: mods `6`, modpacks `4471`, resource packs `12`, shaders `6552`, data packs `6945`. Verify them once via `GET /v1/categories?gameId=432&classesOnly=true`.
- modLoaderType: Forge `1`, Fabric `4`, Quilt `5`. Categories come from `GET /v1/categories?gameId=432&classId=<c>`.
- Files: `GET /v1/mods/<modId>/files?gameVersion=<mc>&modLoaderType=<l>`. `downloadUrl` can be `null` (the author blocked third-party downloads); then show "Download manually on CurseForge" with a link and don't install.
- Batch files: `POST /v1/mods/files {"fileIds":[...]}`. Dependencies: `file.dependencies[] {modId, relationType}`, where `3` = required.
- Fingerprints (identify jars, update checks): `POST /v1/fingerprints {"fingerprints":[...]}`. The fingerprint is **MurmurHash2, seed 1**, computed over the file bytes **with bytes 9, 10, 13 and 32 removed**. Write it yourself in `content/murmur2.rs` with a unit test against a known value.
- Without an API key, hide the CurseForge tab and show "CurseForge needs an API key (see README)".

**Compatibility filter (must be enforced in the backend, not only the UI)**, in `content/filter.rs`, `fn is_compatible(kind, file_meta, instance) -> bool`:
- mods: game versions contain `instance.mc_version` **and** loaders contain the instance loader. A Quilt instance also accepts `fabric`. A Vanilla instance accepts no mods.
- resource packs / data packs: game versions contain `mc_version`.
- shaders: game versions contain `mc_version` (if listed); the loader is `iris`/`optifine`/`canvas`, otherwise anything.
- `install_content` returns `AppError::Incompatible` if this fails. **Unit test:** a 26.x file for a 1.21.11 instance → rejected.

**Install** (`content/install.rs`), with the target folder by kind:
- mods → `mods/`, resource packs → `resourcepacks/`, shaders → `shaderpacks/`.
- data packs → ask which world (list `saves/*`) → `saves/<world>/datapacks/`.
- modpacks → create a **new instance** (see M7 import).
- Pick the newest compatible version (prefer the `release` channel) unless the user chooses a version from the "Versions" dropdown.
- Resolve **required dependencies** recursively with the same filter. If any dependency has no compatible version, abort and name it.
- If the instance has a mod that this file lists as `incompatible`, warn first.
- When installing a shader on a Fabric/Quilt instance without Iris, offer "Install Iris + Sodium too".
- Record the result in `minecraft/.launcher/content.json`: `{ "<filename>": { "source": "modrinth"|"curseforge", "project_id", "version_id"|"file_id", "title", "icon_url", "kind" } }`.

**Optimization preset** (`content/presets.rs`): a "Install optimization mods" button on Fabric/Quilt/Forge instances. It installs those of these Modrinth slugs that have a compatible version and lists the skipped ones:
- Fabric/Quilt: `sodium`, `lithium`, `ferrite-core`, `modernfix`, `immediatelyfast`, `entityculling`, `dynamic-fps`, `iris` (optional checkbox).
- Forge: `ferrite-core`, `modernfix`, `entityculling`, `embeddium`.

**UI**:
- Browse page: source tabs (Modrinth / CurseForge), type tabs (Mods, Modpacks, Resource Packs, Data Packs, Shaders), category chips, sort, and search with a 300 ms debounce.
- A **target instance picker** at the top. The version + loader filter is locked to that instance and shown as a chip.
- Result cards: icon, title, author, downloads, short text and an "Install" button (shows "Installed" if it's in content.json). Clicking a card opens a detail drawer (description rendered as markdown, gallery, versions list).
- A modpack's install button opens "Create instance from modpack".

**Done when:** searching "sodium" for a 1.21.x Fabric instance installs it plus its dependencies. A 26.x-only mod can't be installed (the button is disabled with a tooltip, and a direct backend call returns Incompatible). Category filters change the results, CurseForge works with a key, data pack install asks for a world, and the tests pass.

### M6: Mod management
- `instance_list_content(id, kind)` scans the folder. For mods it reads metadata from the jar:
  - `fabric.mod.json` (`name`, `version`, `icon`, `authors`), `quilt.mod.json` (`quilt_loader.metadata`), `META-INF/mods.toml` (Forge 1.13+, parse `displayName`/`version`), `mcmod.info` (old Forge, JSON array).
  - Fall back to `content.json`, then to the file name.
  - Icons are returned as base64 or cached to `cache/icons/<sha1>.png`.
- **Enable/disable**: rename `x.jar` ↔ `x.jar.disabled` (same for resource/shader packs: `.zip` ↔ `.zip.disabled`). Disabled mods aren't loaded by any loader. The list shows a toggle per row plus bulk actions.
- **Update checker**: collect sha1s, then ask Modrinth `version_files/update` and CurseForge fingerprints (for files whose source is curseforge or unknown). Show "Update available" badges, then "Update" / "Update all": download the new file, delete the old one and update content.json. Show changelogs from the version data.
- Delete with confirmation. "Open folder". Drag & drop jars/zips onto the list to add them (copy into the right folder).

**Done when:** a disabled mod isn't loaded (check the Fabric mod count in the log), and an older Sodium version shows an update which updates correctly.

### M7: Import / export
- **Export** (`instance/export.rs`):
  - Format A, our own `.zip`: `instance.json` + `minecraft/**`. A checkbox tree lets the user choose folders; `logs/`, `crash-reports/`, `natives/` and `.launcher/cache` are excluded by default, `saves/` is optional.
  - Format B, `.mrpack`: `modrinth.index.json` = `{ "formatVersion": 1, "game": "minecraft", "versionId": "<user input>", "name": "<instance name>", "files": [...], "dependencies": { "minecraft": "<mc>", "fabric-loader"|"quilt-loader"|"forge": "<loader version>" } }`. Files that Modrinth knows (look them up by sha1 via `POST /version_files`) go into `files[]` with `path`, `hashes{sha1, sha512}`, `downloads[url]`, `fileSize` and `env`. Everything else goes into `overrides/`.
- **Import** (`instance/import.rs`): look at the zip contents.
  - `instance.json` → our format.
  - `modrinth.index.json` → mrpack: create the instance from `dependencies`, download `files` (verify sha1, skip files whose `env.client == "unsupported"`), then extract `overrides/` and after that `client-overrides/` into `minecraft/`. Only allow file paths that stay inside the instance dir (**reject `..` and absolute paths: zip-slip protection**).
  - `manifest.json` with `"manifestType": "minecraftModpack"` → CurseForge pack: `minecraft.version`, and the loader comes from `minecraft.modLoaders[primary].id` (`"forge-47.2.0"`, `"fabric-0.16.10"`, `"quilt-..."`). Fetch the files via `POST /v1/mods/files` and download them. Files with a null `downloadUrl` get a list of manual links. Extract the `overrides` folder.
  - `mmc-pack.json` + `instance.cfg` → Prism/MultiMC export: read the components `net.minecraft`, `net.fabricmc.fabric-loader`, `org.quiltmc.quilt-loader` and `net.minecraftforge`, then copy `.minecraft/` or `minecraft/`.
  - Any other loader → "Unsupported mod loader".
- UI: an "Import" button on the Instances page (file dialog + drag & drop onto the window); "Export" in the instance menu.
- Unit tests: mrpack export → import round-trip, and zip-slip rejection.

### M8: Screenshots
- `screenshots_list(instance_id | all)` → `{ path, instance_id, created, width, height }`, newest first.
- Display via the Tauri asset protocol: `convertFileSrc(path)`, with `assetProtocol.enable = true` and a scope limited to `$DATA/instances/**` (`tauri.conf.json` → `app.security.assetProtocol`).
- UI: a gallery page (masonry grid, filter by instance), a lightbox with arrows, and Open / Copy image / Show in folder / Delete (confirm).

### M9: Skins
- The current skin comes from the profile (`skins[]`, `state == "ACTIVE"`).
- Upload: `POST https://api.minecraftservices.com/minecraft/profile/skins` (Bearer, multipart: `variant` = `classic`|`slim`, `file` = PNG). Validate first: PNG, 64×64 or 64×32.
- Reset: `DELETE https://api.minecraftservices.com/minecraft/profile/skins/active`.
- Capes: list them from the profile. Select with `PUT /minecraft/profile/capes/active {"capeId": ".."}`; hide with `DELETE /minecraft/profile/capes/active`.
- Skin library: saved PNGs in `DATA/skins/<uuid>.png` + `skins.json` (`name`, `variant`), with one-click apply.
- UI: a 3D preview with **skinview3d** (rotate, walk animation), classic/slim toggle, drag & drop PNG, and the library grid.
- Only Microsoft accounts can change skins. For offline accounts show "Skins need a Microsoft account".

### M10: Server list
- `servers.dat` is **uncompressed NBT**: a root compound with list `servers` of compounds `{ name: String, ip: String, icon?: String (base64 PNG), acceptTextures?: Byte, hidden?: Byte }`. Read and write it with `fastnbt` and keep unknown fields.
- UI tab "Servers" in the instance: list (icon, name, address), add/edit/delete/reorder, and a "Join" button that launches the instance with quick-join (M4).
- Optional ping (Server List Ping protocol) for MOTD/players; can be skipped in v1.
- Unit test: read → write → read equality with a fixture file.

### M11: Discord Rich Presence + auto-updater
- Discord: only if `DISCORD_APP_ID` is set and the `discord_rpc` setting is on. In the launcher it shows "In launcher". While a game runs it shows details = instance name, state = `"<mc version> · <loader>"` and the start timestamp. Reconnect silently when Discord isn't running.
- Updater: `tauri-plugin-updater`. Generate a key pair with `npm run tauri signer generate`; the public key goes in `tauri.conf.json` and the private key is **never committed** (README explains the env vars `TAURI_SIGNING_PRIVATE_KEY`). Endpoint: `https://github.com/IanFengris/Mc-Client/releases/latest/download/latest.json`. Check on startup when `auto_update` is on, show a banner "Update available → Restart".

### M12: Rust instances (Horizon)
- Releases: `GET https://api.github.com/repos/horizon-rust/horizon/releases`. Game releases are tagged `v*`; ignore `launcher@*` tags.
- Pick the asset for the OS (Windows x64 / Linux x64). Inspect the real asset names at implementation time and match on OS+arch keywords. Download and extract to `DATA/horizon/<tag>/`.
- Horizon needs the user's own Minecraft 26.3 files. **Read Horizon's README/docs at implementation time** to find out how it locates game files and which CLI args it takes (game dir, username, uuid, access token). Then provide them: our launcher installs vanilla 26.3 (M4 install steps) and passes the paths/account. If Horizon can't take an account from outside, launch it plainly and say so in the UI.
- A Rust instance has no Mods/Loader tabs. It shows the banner from §0, a Horizon version picker, an "Update Horizon" button and logs (stdout).
- **Done when:** a Rust instance downloads Horizon and starts it, or, if Horizon's CLI makes that impossible, the limitation is documented in the README and the UI.

---

## 6. Frontend (Svelte 5)
### 6.1 Structure
```
src/
  main.ts, App.svelte, app.css (Tailwind + CSS variables)
  lib/
    api.ts          (typed wrappers around invoke(): one function per backend command)
    events.ts       (listen() helpers for task://, game://, auth://)
    stores.ts       (settings, accounts, instances, tasks, currentPage, selectedInstance) using Svelte 5 runes in .svelte.ts files
    i18n.ts         (see 6.3)
    app.ts          (appName)
    types.ts        (TS mirrors of the Rust structs)
  i18n/en.json, i18n/de.json
  components/  Button, IconButton, Modal, Drawer, Toggle, Slider, Select, Tabs, Card, Toast, TaskList, Avatar, Badge, ConfirmDialog, EmptyState
  pages/       Home, Instances, InstanceDetail (tabs: Overview, Mods, Resource Packs, Shaders, Servers, Screenshots, Logs, Settings), Browse, Skins, Screenshots, Settings, Accounts
```

### 6.2 Layout and look
- **Home** = the big play screen: full-bleed background (user image or default gradient), the instance's name and version, a big **Play** button, a dropdown to pick the instance, and "recently played" cards below.
- All other pages: a **left sidebar** (icons + labels: Home, Instances, Browse, Skins, Screenshots, Settings; the account switcher at the bottom) and the content on the right with cards/lists.
- Theme: CSS variables (`--bg`, `--surface`, `--text`, `--accent`, ...) on `:root[data-theme=dark|light]`. The accent color comes from settings. Rounded corners (12px), subtle shadows and 150 ms transitions. Respect `prefers-reduced-motion`.
- Accessibility: every icon button has an `aria-label`, everything works by keyboard (focus rings visible) and text contrast is at least 4.5:1.
- Use the custom title bar (`decorations: false`) **only** if it is easy; otherwise keep the native one.

### 6.3 i18n
`i18n.ts`: load `en.json` (fallback) and the selected language. `t(key, vars?)` returns `dict[key] ?? en[key] ?? key` with `{var}` replacement. It is a reactive store, so switching the language re-renders everything. **No hard-coded UI strings in components.**

### 6.4 Instance settings tab
- Memory: min/max sliders (max = system RAM − 1 GB, step 256 MB) plus the "use defaults" toggle.
- Java: auto / custom path (file picker) and extra JVM args (textarea, one per line).
- Launch: window size/fullscreen, wrapper, env vars (key/value list), extra game args, and the **command preview / override editor** (monospace textarea, "Reset to generated" button).
- Client mod: on/off (Fabric/Quilt only; hidden for Forge/Vanilla/Rust).
- Version: change MC version / loader / loader version.

---

## 7. Shared models (mirror them exactly in `types.ts`)
`Instance` (§3.2), `Account` (§3.3), `Settings` (§3.1), `TaskProgress`, `LogLine {time, level, thread, text}`, `ContentItem {file_name, enabled, kind, title, version, authors, icon, source?, project_id?, update?: {version_name, file_url}}`, `SearchHit {source, project_id, slug, title, author, description, icon_url, downloads, categories, compatible: bool}`, `Server {name, ip, icon?}`, `Screenshot`, `SkinEntry`.

---

## 8. In-game client mod (`client-mod/`, Fabric/Quilt only)
### 8.1 Setup
- Generate it with the Fabric template generator (`https://fabricmc.net/develop/template/`) using the **latest 1.21.x**, Mojang mappings and Java 21. Mod id `mcclient` (placeholder, kept in one place in `gradle.properties`).
- `fabric.mod.json`: `"environment": "client"`, entrypoint `client: <pkg>.ClientMod`, `depends: { fabricloader, minecraft: "~<version>", "fabric-api": "*" }`.
- Bundle the needed Fabric API modules with `include(modImplementation(fabricApi.module("<name>", fabricApiVersion)))` (key-binding-api-v1, lifecycle-events-v1, rendering-v1, networking-api-v1 if needed, resource-loader-v0). Then the launcher doesn't need to install Fabric API. If the user also has Fabric API, Fabric Loader picks the newest version automatically.
- Build: `./gradlew build` → `build/libs/mcclient-<modver>+<mc>.jar`.

### 8.2 Core classes
```
<pkg>/ClientMod.java              entrypoint: load config, register modules, keybinds, events
<pkg>/module/Module.java          abstract: id, nameKey, iconId, Category, boolean enabled, List<Setting<?>> settings, onEnable(), onDisable(), onTick()
<pkg>/module/ModuleManager.java   static list + lookup by id; static fields like Zoom.INSTANCE for fast access from mixins
<pkg>/setting/{Setting, BoolSetting, IntSetting(min,max), FloatSetting(min,max,step), KeySetting, ColorSetting, EnumSetting}.java
<pkg>/config/Config.java          Gson (comes with Minecraft): load/save config/mcclient.json; saves on menu close and on game exit
<pkg>/gui/ModuleGridScreen.java   the Right-Shift menu
<pkg>/gui/ModuleSettingsScreen.java
<pkg>/mixin/...                   one mixin class per hook, named <Target>Mixin
```
**Performance rules for all modules:**
- Mixins first check a plain `static boolean` (e.g. `if (!ItemPhysics.enabled) return;`) and do nothing else when the module is off.
- No allocations in render paths: reuse `Vector3f` and `Matrix4f`, no streams or lambdas per frame.
- Expensive work (minimap colors) runs incrementally or on a background thread with results applied on the render thread.
- Never block the render thread with IO; config saves run off-thread.

### 8.3 Right-Shift menu (module grid)
- `KeyBindingHelper.registerKeyBinding(new KeyMapping("key.mcclient.menu", InputConstants.Type.KEYSYM, GLFW.GLFW_KEY_RIGHT_SHIFT, "category.mcclient"))`. It is rebindable in the vanilla Controls screen. Check `wasPressed`/`consumeClick` in `ClientTickEvents.END_CLIENT_TICK` and open the screen only when `minecraft.screen == null`.
- `ModuleGridScreen extends Screen`: a semi-transparent dark background, a title, category filter buttons (All, Visual, HUD, Utility) and a search box.
  - A responsive grid of tiles (about 90×90): icon (texture `assets/mcclient/textures/gui/modules/<id>.png`), name and an on/off pill (accent color when on).
  - Left-click a tile to toggle it. Right-click or the gear button opens `ModuleSettingsScreen`, which has sliders (`AbstractSliderButton`), toggles (`CycleButton.onOffBuilder`), key fields and color pickers (hex field + preview).
  - Esc closes the screen and saves.
- Default to 1.21 GUI APIs (`GuiGraphics`). Rendering APIs change between 1.21.x versions; follow the API of the version you build for.

### 8.4 Zoom
- Keybind (default `C`), hold to zoom. Settings: zoom factor (2–10, default 4), scroll to adjust, smooth zoom (lerp per frame), reduce mouse sensitivity while zoomed, hide hand while zoomed.
- Hook: a mixin on `GameRenderer#getFov` (the return value, divided by the current zoom). For mouse sensitivity, a mixin on `MouseHandler#turnPlayer` (scale the delta). Scroll: a mixin on `MouseHandler#onScroll` → cancel when zooming and change the factor.

### 8.5 Reconnect
- Remember the last server: a mixin on `ConnectScreen#startConnecting(...)` saves `ServerAddress` + `ServerData`.
- A mixin on `DisconnectedScreen#init` adds a **"Reconnect"** button under the existing one. It calls `ConnectScreen.startConnecting(parent, minecraft, address, serverData, false, null)`; match the signature of your MC version.
- Auto-reconnect setting (off by default) with a delay (1–60 s, default 5). The button then shows "Reconnect (5)" counting down in `tick()`. Clicking "Cancel auto-reconnect" stops it.

### 8.6 Minimap + waypoints
- **Minimap** (HUD, top-right; settings: size 64–256, zoom 1–4, square/round, rotate with player, show coords, show entities (players only, off by default for performance)):
  - A per-chunk color cache: `Map<Long chunkPos, int[256] argb>`. For each column, color = `blockState.getMapColor(level, pos).calculateRGBColor(MapColor.Brightness.NORMAL)` at the `Heightmap.Types.WORLD_SURFACE` height, plus height shading vs. the north neighbour, plus water depth shading.
  - Fill it on `ClientChunkEvents.CHUNK_LOAD`. Recompute dirty chunks on block updates, throttled to at most N chunks per tick. Drop entries on `CHUNK_UNLOAD` and on world change.
  - Draw into one `NativeImage` / `DynamicTexture` sized to the map and re-upload only when it changed (at most every 2nd tick). Draw the player arrow on top and the waypoint markers at the edge.
  - Hide it when the F3 debug screen or the GUI is hidden (F1).
- **Waypoints**: stored in `config/mcclient/waypoints/<server-or-world>.json` with `{ name, x, y, z, dimension, color, visible }`.
  - Keybind (default `B`) opens "Add waypoint" pre-filled with the current position. There is also a list screen (edit/delete/toggle).
  - In-world rendering: a beacon-like beam (optional) plus a label with the distance, always facing the camera, scaled with distance and clamped. Use the Fabric world-render event of that MC version (`WorldRenderEvents.AFTER_TRANSLUCENT` or its successor).
  - Optional: create a death waypoint automatically on death.

### 8.7 Item physics + particles
- **Item physics**: a mixin in `ItemEntityRenderer#render`. On the ground, replace the bobbing/rotation with a flat orientation (rotate 90° on X, random fixed Y rotation seeded by the entity id). In the air, spin depending on the velocity. Settings: rotation speed. Blocks lie on their side.
- **Particles**: a mixin in `ParticleEngine#createParticle` / `add`. Settings: global multiplier 0–100% (drop particles at random with a cheap counter, no `Random` allocation), per-type toggles for common noisy types (block break, explosion, crit, rain splash, potion swirls). Option "Always show crit particles" multiplies crits (common PvP client feature).

### 8.8 Own name tag + view model
- **Own name tag in third person**: a mixin on `LivingEntityRenderer#shouldShowName` (or the render-state equivalent in 1.21.2+): return true when the entity is the local player, the camera isn't first person and the module is on.
- **View model**: a mixin in `ItemInHandRenderer#renderArmWithItem`. Before rendering, apply the main-hand/off-hand `PoseStack.translate(x, y, z)`, `scale(s)` and rotations (X/Y/Z degrees) from the settings. Settings are per hand, ranges −2..2 / 0.1..2 / −180..180, and there is a "Reset" button.

### 8.9 Launcher injection (launcher side, `client_mod.rs`)
- CI/dev: copy the built jars to `launcher/src-tauri/resources/client-mod/` together with `index.json`: `[{ "file": "mcclient-1.0.0+1.21.4.jar", "mc_versions": ["1.21.4"] }]`. Bundle the folder via `tauri.conf.json` → `bundle.resources`.
- At launch, if `instance.client_mod_enabled`, the loader is Fabric/Quilt and `index.json` has a jar for `mc_version`: copy it to `instances/<id>/clientmod/` and add the JVM arg `-Dfabric.addMods=<path>` for Fabric or `-Dloader.addMods=<path>` for Quilt. The jar never appears in `mods/`.
- If there is no jar for that version, the instance settings show "Client features are not available for <mc_version> yet".

### 8.10 Multi-version (later)
Start with one MC version. Once v1 works, add more 1.21.x versions with **Stonecutter** (one source tree, version-specific comments), or a branch per version if that's too complex.

---

## 9. Tests and verification
**Rust unit tests (`cargo test` in `launcher/src-tauri`)**: rules evaluation, arg building (new + old fixtures), library maven path building, offline UUID, murmur2 fingerprint, the compatibility filter (26.x mod on 1.21.11 → rejected; Fabric mod on Quilt → accepted; mod on Vanilla → rejected), the servers.dat round-trip, the mrpack round-trip, zip-slip rejection, and mod enable/disable rename.

**Frontend**: `npm run check` (svelte-check) with 0 errors.

**Manual end-to-end (do it after M4, M5 and M12)**:
1. `npm run tauri dev`. Add an offline account and a second one; switch between them and remove one.
2. Create a Fabric 1.21.x instance, install Sodium + Iris via Browse (the dependencies come along) and try a 26.x mod (it's blocked). Launch it; logs stream; the title screen shows.
3. Start a second instance with the same account → both run and the warning toast appears.
4. Disable Sodium, launch, and confirm it's not loaded. Enable it again and run the update check.
5. Edit memory and the custom command; confirm them with the process args (Task Manager / `ps`).
6. Export as `.mrpack`, import it, and launch the import.
7. Screenshots: press F2 in game and see the screenshot in the gallery.
8. Servers: add one, join it with the Join button.
9. Vanilla 1.8.9 and Forge 1.12.2 + 1.20.1 launch.
10. Client mod: `cd client-mod && ./gradlew runClient`, then test Right-Shift → grid, toggle each module, zoom, minimap + waypoint, item physics, particles at 0%, own name tag in F5, view model sliders, and disconnect from a server → reconnect + auto-reconnect countdown. Then run it in a launcher-created instance with Sodium + Iris + a shader pack and check the FPS with the mod's modules on vs. the mod removed: no noticeable drop.
11. Rust instance: Horizon downloads/starts or shows the documented limitation, and the banner is visible.

## 10. What the user must provide
- **Azure app client ID** + approval for Minecraft API access (for Microsoft login).
- **CurseForge API key** (console.curseforge.com).
- **Discord application ID** (optional, for Rich Presence).
- Updater signing key (generated locally and kept secret).
- Installed: Rust stable, Node 20+, JDK 21; on Windows the WebView2 runtime (built into Windows 11).
