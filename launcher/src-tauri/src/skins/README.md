# skins

The skin library and the signed-in player's skin and capes.

- `mod.rs`: library in `DATA/skins/` (`skins.json` and `<id>.png`), PNG validation.
- `import.rs`: loads a skin from a file, https address or player name (not saved yet).
- `mojang.rs`: profile, upload, reset and capes of a Microsoft account.
- Commands: `../commands/skins.rs`.

APIs: `api.mojang.com`, `sessionserver.mojang.com`, `textures.minecraft.net` (public) and
`api.minecraftservices.com/minecraft/profile` (needs the account's token, never sent to the UI).
