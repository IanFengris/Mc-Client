# content

Mods, resource packs, shaders and data packs.

- `mod.rs`: shared types and the compatibility rule (never install what can't run).
- `modrinth.rs` (api.modrinth.com) and `curseforge.rs` (api.curseforge.com, needs
  `CURSEFORGE_API_KEY` at build time).
- `install.rs`: downloads a project and its required dependencies.
- `local.rs`: lists, enables, disables, updates and deletes installed files.

`minecraft/.launcher/content.json` remembers where installed files came from.
