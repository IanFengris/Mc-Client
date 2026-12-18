# discord

Discord Rich Presence: "In launcher", or the instance, version, loader and play time of a running game.

- Entry point: `start` (called in `lib.rs`); `Playing` is stored in `state::Running` while a game runs.
- Needs `DISCORD_APP_ID` at build time and the `discord_rpc` setting. Talks only to the local Discord app.
- A background thread updates every few seconds and reconnects silently.
