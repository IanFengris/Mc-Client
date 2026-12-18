# instance/export

Saves an instance as our own `.zip` (`instance.json` + `minecraft/**`) or as a Modrinth `.mrpack`.

- `mod.rs`: what can be selected, the file walk (links are skipped) and our own format.
- `mrpack.rs`: files Modrinth knows are listed by address, the rest goes into `overrides/`.
  External API: api.modrinth.com `POST /v2/version_files`.
- Settings that hold commands or environment variables are never exported.
