# skins

The Skins page (`pages/Skins.svelte`): library, 3D preview, capes.

- `library.svelte.ts`: page state and every action; the components only call it.
- `SkinRail`, `CapePicker`: left side. `SkinGrid`, `SkinCard`: right side.
- `SkinModal` and `SkinSource`: add (name, URL, file, drag and drop) and edit.
- `SkinViewer`: live 3D model. `render.ts`: still pictures for cards and capes.

3D drawing uses `skinview3d`. The backend is `src-tauri/src/skins/`.
