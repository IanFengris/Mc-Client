# McClient

A Minecraft launcher written in Rust (Tauri + Svelte), with an optional in-game client mod.
`McClient` is a placeholder name.

Not an official Minecraft product. Not approved by or associated with Mojang, Microsoft or Prism Launcher.

## Status
**Works:** offline accounts, instances, launching Vanilla, Fabric, Quilt and Forge, live logs,
several games at once, start settings, Modrinth search and install, mod management, English/German.

**Built but untested** (needs your own keys): Microsoft login, CurseForge.

**Not built yet:** import/export and modpacks, screenshots, skins, server list, Discord status,
auto-updater, Rust (Horizon) instances, the in-game client mod. Linux has not been tried.

The roadmap is in [docs/PLAN.md](docs/PLAN.md), the code layout in
[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Build
Needs stable Rust, Node 20+ and, on Windows, the Visual Studio C++ Build Tools.

```sh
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

## License
GPL-3.0-only, see [LICENSE](LICENSE).
