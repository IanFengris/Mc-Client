# horizon

Rust instances run [Horizon](https://github.com/horizon-rust/horizon); we only download and start it.
Entry points: `prepare` (used by `commands/launch.rs`), `status`, `release::install_latest`.

- Microsoft account: the Nightly game build is started directly (Horizon's Launch API). Vanilla 26.3
  is installed first and `horizon-prepare` turns it into resources; the session goes over stdin.
- Otherwise: Horizon only allows owners of the game, so its own launcher is started and signs the
  player in. Its data stays in `DATA/horizon/launcher-data`, self-update is off.

Downloads come from the official GitHub releases and must match their `SHA256SUMS`.
