# auth

Player accounts.

- `mod.rs`: the account list in `accounts.json` (add, select, remove).
- `offline.rs`: accounts without login, for testing and offline play.
- `microsoft.rs`: device code login (Microsoft, Xbox Live, XSTS, Minecraft services).
- `store.rs`: login tokens in the operating system's credential store.

Microsoft login needs `MS_CLIENT_ID` at build time. Tokens are never written to a file.
