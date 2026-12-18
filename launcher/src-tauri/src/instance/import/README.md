# instance/import

Turns an archive into a new instance: our own `.zip`, Modrinth `.mrpack`, CurseForge pack and
Prism/MultiMC export. Entry point: `mod.rs::import`.

- Every archive is treated as hostile: `archive.rs` checks all entry names (no zip-slip, links or
  absolute paths) and caps sizes; `download.rs` only fetches https and verifies sha1.
- `mrpack.rs`, `curseforge.rs` and `prism.rs` each turn their format into a `Plan`.
- Options that would run programs (command, Java path, arguments, environment) are never imported.
- External APIs: api.curseforge.com (`/mods/files`, `/mods`), needs `CURSEFORGE_API_KEY`.
