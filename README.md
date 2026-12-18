# McClient

A Minecraft launcher written in Rust (Tauri 2 + Svelte 5), in the spirit of Prism Launcher but with a
nicer interface, plus an optional in-game client mod that the launcher injects for you.
`McClient` is a placeholder name.

Not an official Minecraft product. Not approved by or associated with Mojang, Microsoft or Prism Launcher.

## Features

**Launcher**
- **Instances:** Vanilla, Fabric, Quilt and Forge; per-instance Java, memory and start settings;
  several games at once with live logs; clone, export and import.
- **Content:** Modrinth and CurseForge search and install, enable/disable mods.
- **Packs:** import and export of own zips, `.mrpack`, CurseForge and Prism packs (drag and drop works).
- **Accounts:** Microsoft login and offline accounts.
- **Skins:** a skin library with 3D preview (add by file, username or URL), apply skins and capes.
- **Screenshots:** gallery with viewer, copy, delete.
- **Servers:** edit each instance's server list and join with one click.
- **Rust instances:** Minecraft 26.3 through Horizon (no Java mods there).
- **Extras:** Discord status, signed auto-updater, English and German.
- **Look:** 15 colour styles (Night, Aurora, Onyx, ...), light/dark/system theme and a custom accent.

**In-game client mod** (Fabric and Quilt, Minecraft 1.21 to 26.4.1)
Right Shift opens a menu in your launcher's colours with zoom, reconnect, item physics, particle
settings, own name tag and view model. See [client-mod/README.md](client-mod/README.md).

## Status

Everything above is built. These parts need your own keys or account and have **not been tested**:
Microsoft login, applying skins and capes, starting Horizon's game directly, CurseForge, the real
Discord app and installing an update. Linux has not been tried yet.

## Repository layout

| Folder | Contents |
|---|---|
| `launcher/` | The app: Svelte UI in `src/`, Rust backend in `src-tauri/` |
| `client-mod/` | The in-game mod (Fabric, one build per Minecraft version via Stonecutter) |
| `docs/` | [PLAN.md](docs/PLAN.md) (roadmap and rules), [ARCHITECTURE.md](docs/ARCHITECTURE.md) (code layout) |

Every feature lives in its own folder with its own README.

## Build and run

Needs stable Rust, Node 20+ and, on Windows, the Visual Studio C++ Build Tools.
The mod needs Java 25.

```sh
cd client-mod && ./gradlew buildAll && cd ..   # the in-game mod (19 jars)
cd launcher
npm install
npm run tauri dev    # run the launcher
```

Checks (all must pass before a commit):

```sh
cd launcher
npx prettier --check src && npm run check
cd src-tauri
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

## Optional keys

Read at build time. Never commit them.

| Variable | Enables |
|---|---|
| `MS_CLIENT_ID` | Microsoft login |
| `CURSEFORGE_API_KEY` | CurseForge search |
| `DISCORD_APP_ID` | Discord Rich Presence |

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
