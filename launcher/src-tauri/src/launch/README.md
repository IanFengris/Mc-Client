# launch

Turns an instance into a running game.

1. `version.rs`: load the version JSON (Mojang, merged with Fabric, Quilt or Forge).
2. `files.rs`: download libraries, assets and the client jar, unpack natives.
3. `java.rs`: download Mojang's Java runtime for that version.
4. `args.rs`: build the command line.
5. `process.rs`: start the game and forward its log (`log_parser.rs`).

`tree.rs` ends a stopped program with everything it started.

Rust instances go through `horizon/`, which reuses `process.rs`.

`forge.rs` runs Forge's installer. `rules.rs` decides which entries apply to this system.
