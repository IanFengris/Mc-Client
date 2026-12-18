# McClient

A Minecraft launcher written in Rust (Tauri + Svelte), with an optional in-game client mod.
`McClient` is a placeholder name.

Not an official Minecraft product. Not approved by or associated with Mojang, Microsoft or Prism Launcher.

## Status
**Works:** offline accounts, instances, launching Vanilla, Fabric, Quilt and Forge, live logs,
several games at once, start settings, Modrinth search and install, mod management, import and
export (own zip, mrpack, CurseForge and Prism packs), screenshots, skins, server list, Discord
status, auto-updater, Rust instances through Horizon (26.3 only), 15 colour styles, English/German.

**In-game features** (Fabric and Quilt, Minecraft 1.21 to 26.4.1): Right Shift opens a menu in your
launcher's colours with zoom, reconnect, item physics, particle settings, own name tag and view model.
See [client-mod/README.md](client-mod/README.md).

**Built but untested** (needs your own keys or account): Microsoft login, applying skins and capes,
starting Horizon's game directly, CurseForge, the real Discord app, installing an update. Linux has
not been tried.

The roadmap is in [docs/PLAN.md](docs/PLAN.md), the code layout in
[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Build
Needs stable Rust, Node 20+ and, on Windows, the Visual Studio C++ Build Tools.

```sh
cd client-mod && ./gradlew buildAll && cd ..   # the in-game mod, needs Java 25
cd launcher
npm install
npm run tauri dev    # run
npm run check        # type check
cd src-tauri && cargo test
```

## Optional keys (read at build time, never commit them)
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
