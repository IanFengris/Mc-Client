# instance

One folder per installation in `DATA/instances/<id>/`, described by `instance.json`.
The game directory inside it is `minecraft/`.

`mod.rs` lists, creates, updates, clones and deletes instances. Deleting moves the folder
to the system trash.
`export/` and `import/` turn instances into archives and back; each has its own README.
