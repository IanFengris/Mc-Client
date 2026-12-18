# content

Mods, resource packs, shaders and data packs.

- `mod.rs`: shared types and the compatibility rule (never install what can't run).
- `mod.rs` also holds `Filters` and `Sort`, what the Browse page searches with (query, categories, sort,
  "only compatible" or a chosen version and loader).
- `modrinth.rs`: the Modrinth API (api.modrinth.com), the only content source; builds the search facets.
- `install.rs`: downloads a project and its required dependencies.
- `local.rs`: lists, enables, disables, updates and deletes installed files.

`minecraft/.launcher/content.json` remembers where installed files came from.
