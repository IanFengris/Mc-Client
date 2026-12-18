# McClient

A Minecraft launcher written in Rust (Tauri 2 + Svelte 5 + Tailwind v4), in the spirit of Prism
Launcher but with a nicer interface, plus an optional in-game client mod that the launcher injects
for you. `McClient` is a placeholder name.

Not an official Minecraft product. Not approved by or associated with Mojang, Microsoft or Prism Launcher.

**Contents:** [Features](#features) · [Status](#status) · [How it works](#how-it-works) ·
[Repository layout](#repository-layout) · [Build and run](#build-and-run) ·
[Optional keys](#optional-keys) · [Data folder](#data-folder) · [Contributing](#contributing) ·
[Releases and updates](#releases-and-updates) · [License](#license)

## Features

### Launcher
| Area | What it does |
|---|---|
| **Instances** | Vanilla, Fabric, Quilt and Forge. Each instance has its own game folder, Java, memory and start settings. Clone, edit, open the folder, delete. Several games can run at once, each with live logs and a Stop button. |
| **Content** | Search and install mods, resource packs and shaders from Modrinth and CurseForge. Enable or disable installed mods without deleting them. |
| **Packs** | Import and export modpacks: own zip, `.mrpack` (Modrinth), CurseForge and Prism packs. Drag a file onto the window or use the Import button. Export lets you choose the folders to include. |
| **Accounts** | Microsoft login (device code) and offline accounts. Several accounts, switchable from the sidebar. |
| **Skins** | A skin library with a 3D preview. Add skins from a PNG file, a Minecraft username or a URL; pick classic or slim; apply a skin and choose a cape (Microsoft accounts). |
| **Screenshots** | A gallery of every instance's screenshots with a viewer: copy, open, show in folder, delete. |
| **Servers** | Edit an instance's multiplayer list (the same `servers.dat` the game uses), see the MOTD and ping, and join with one click. |
| **Rust instances** | Minecraft 26.3 only, run through Horizon. Horizon is not bundled: the launcher downloads its release, checks the SHA256 sum and starts it. Java mods do not work there. |
| **Extras** | Discord status, a signed auto-updater, English and German. |

### Look
15 colour styles taken from the project website: crimson, ember, mocha, gold, forest, mint, aurora,
ocean, night (default), midnight, amethyst, synthwave, rose, steel and onyx. Each works with a light,
dark or system theme and an optional custom accent colour. Pick them in **Settings → Appearance**;
the change applies instantly.

### In-game client mod
For Fabric and Quilt, Minecraft 1.21 to 26.4.1 (19 builds). Press **Right Shift** in game to open a
menu of modules, drawn in the colours of the style you picked in the launcher (no vanilla buttons):

- **Zoom**, **Reconnect** (buttons on the disconnect screen), **Item physics**
- **Particles** settings, **Own name tag**, **View model** (hand position and size)

Every module can be switched on or off and has its own settings screen. More in
[client-mod/README.md](client-mod/README.md).

## Status

Everything above is built and was clicked through in the running app on Windows.

**Not tested yet** (needs your own keys or account, or another system):
- Microsoft login, applying skins and capes, starting Horizon's game directly
- CurseForge, the real Discord app, installing an update
- Linux (the code targets it, but it has never been run there)
- The Right Shift menu in the real game on versions other than 1.21.4

## How it works

```
Svelte UI (launcher/src)  <-- invoke() / events -->  Rust backend (launcher/src-tauri)
                                                          |  downloads + starts
                                                          v
                                                     Minecraft (Java) <- client mod (client-mod/)
```

1. **Play** in the UI calls a Rust command. The backend downloads the game, libraries, assets, Java
   and the loader if they are missing, then builds the launch command and starts Minecraft.
2. If the instance has the client mod enabled, the launcher writes `config/mcclient-theme.json` (your
   palette) and adds the matching mod jar with `-Dfabric.addMods` / `-Dloader.addMods`. The mod is
   never copied into your mods folder.
3. Game output streams to the Logs page. When the game ends, playtime and the Discord status update.

Details: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md). Roadmap and rules: [docs/PLAN.md](docs/PLAN.md).

## Repository layout

| Folder | Contents |
|---|---|
| `launcher/src/` | Svelte UI: `pages/`, `components/` (shared pieces in `components/ui/`), `lib/`, `i18n/`, `styles/` |
| `launcher/src-tauri/` | Rust backend: `auth/`, `instance/`, `launch/`, `content/`, `skins/`, `screenshots/`, `servers/`, `horizon/`, `discord/`, `commands/` |
| `client-mod/` | The in-game mod, one source tree built for every Minecraft version with Stonecutter |
| `docs/` | `PLAN.md` (roadmap and rules), `ARCHITECTURE.md` (code layout) |

Every feature lives in its own folder with its own short README.

## Build and run

Needs stable Rust, Node 20+ and, on Windows, the Visual Studio C++ Build Tools. The client mod needs
Java 25.

```sh
cd client-mod && ./gradlew buildAll && cd ..   # the in-game mod, 19 jars (not in git)
cd launcher
npm install
npm run tauri dev    # run the launcher with hot reload
```

If `npm run tauri dev` says `cargo` was not found, add `~/.cargo/bin` to your `PATH`. If it says
another Vite dev server is running, close that one first (it holds port 1420).

### Checks
Run these before every commit; all of them must pass.

```sh
cd launcher
npx prettier --check src && npm run check
cd src-tauri
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

For the client mod, `./gradlew buildAll` must succeed.

## Optional keys

Read at build time. Never commit them.

| Variable | Enables |
|---|---|
| `MS_CLIENT_ID` | Microsoft login |
| `CURSEFORGE_API_KEY` | CurseForge search |
| `DISCORD_APP_ID` | Discord Rich Presence |

Without a key the matching feature stays switched off.

## Data folder

| System | Default location |
|---|---|
| Windows | `%APPDATA%\McClient\data` |
| Linux | `~/.local/share/mcclient` |

It holds instances, accounts, skins, downloaded game files and settings. You can move it in
Settings; the chosen path is remembered in `bootstrap.json` in the default folder.

## Contributing

The code must stay maintainable by a normal person. The short version of the rules in
[docs/PLAN.md §0](docs/PLAN.md):

- Code, comments and UI text are in **English**. German lives only in `de.json` / `de_de.json`.
- One feature per folder, files under about 300 lines, functions under about 50, a doc comment on
  every public item, a README in every feature folder.
- No `unwrap()` outside tests, constants instead of magic values, error messages that say what to do.
- Supported loaders are exactly Vanilla, Fabric, Quilt and Forge.
- Commit small and often. Never commit secrets or the updater key.

How to add a command, a page, a palette or a client mod module is explained in
[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) and [client-mod/README.md](client-mod/README.md).

## Releases and updates

The launcher looks for `latest.json` in the newest GitHub release and installs only packages signed
with the updater key. The public key is in `launcher/src-tauri/tauri.conf.json`; the private key is
in `%USERPROFILE%\.tauri\mcclient.key` and must never be committed. **Back it up**: without it,
installed launchers can't be updated anymore.

For every release, **first** raise `version` in `tauri.conf.json`, then build a signed release from
`launcher/` (PowerShell):

```powershell
$env:TAURI_SIGNING_PRIVATE_KEY = "$env:USERPROFILE\.tauri\mcclient.key"
# The key has no password: press Enter if the build asks for one.
npm run tauri build -- --config src-tauri/tauri.release.conf.json
```

Attach the installer and a `latest.json` to the GitHub release
([format](https://v2.tauri.app/plugin/updater/#static-json-file)). On Windows `latest.json` points at
the `-setup.exe`, with the content of its `.sig` file as `signature`. On Linux only the AppImage can
update itself.

## License

GPL-3.0-only, see [LICENSE](LICENSE).
