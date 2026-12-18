# McClient

A Minecraft launcher written in Rust (Tauri + Svelte), with an optional in-game client mod.
`McClient` is a placeholder name.

Not an official Minecraft product. Not approved by or associated with Mojang, Microsoft or Prism Launcher.

## Status
**Works:** offline accounts, instances, launching Vanilla, Fabric, Quilt and Forge, live logs,
several games at once, start settings, Modrinth search and install, mod management, English/German.

**In-game features** (Fabric and Quilt, Minecraft 1.21 to 26.4.1): Right Shift opens a menu with zoom,
reconnect, item physics, particle settings, own name tag and view model.
See [client-mod/README.md](client-mod/README.md).

**Rust instances** (Minecraft 26.3 only) run [Horizon](https://github.com/horizon-rust/horizon),
downloaded from its official releases. McClient has no game code of its own. Limitations:
- Horizon only lets an owner of Minecraft start it. With a Microsoft account selected, McClient
  starts its Nightly build directly (untested, see below). Without one, "Play" opens Horizon's own
  launcher, where you sign in; the game is then installed and started there.
- Java mods, Fabric/Quilt/Forge and Java shader mods do not work, and there is no version picker.

**Built but untested** (needs your own keys): Microsoft login, CurseForge, the direct Horizon start.

**Not built yet:** import/export and modpacks, screenshots, skins, server list, Discord status,
auto-updater. Linux has not been tried.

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

## License
GPL-3.0-only, see [LICENSE](LICENSE).
