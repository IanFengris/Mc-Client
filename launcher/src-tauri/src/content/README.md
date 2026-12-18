# content

Mods, resource packs, shaders and data packs.

- `mod.rs`: shared types and the compatibility rule (never install what can't run).
- `modrinth.rs`: the Modrinth API (api.modrinth.com), the only content source.
- `install.rs`: downloads a project and its required dependencies.
- `local.rs`: lists, enables, disables, updates and deletes installed files.

`minecraft/.launcher/content.json` remembers where installed files came from.
