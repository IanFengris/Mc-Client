# components/instances

- `InstanceCard.svelte`: one card of the Instances page, with the Play button, shortcuts and the
  right-click menu. The page (`pages/Instances.svelte`) does the actual work through its callbacks.
- `ImportButton.svelte` (file dialog and drag & drop), `ImportStatus.svelte` (progress, manual
  downloads) and `import.svelte.ts` (state): backend `instance/import`.
- `ExportDialog.svelte` and `ExportTree.svelte`: backend `instance/export`.
