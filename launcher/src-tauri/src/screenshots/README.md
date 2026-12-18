# screenshots

The screenshots Minecraft saved in `instances/<id>/minecraft/screenshots/`.

- `mod.rs`: lists them (size read from the PNG header) and turns an instance ID and file name from
  the UI into a safe path.
- `../commands/screenshots.rs`: list, open, show in folder, copy to clipboard, move to the trash.

The UI shows the images through the asset protocol. Only the listed screenshot folders are allowed,
at runtime. No external APIs.
