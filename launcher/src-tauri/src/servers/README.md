# servers

The multiplayer server list of an instance, stored where Minecraft keeps it:
`instances/<id>/minecraft/servers.dat` (uncompressed NBT). Unknown fields are kept.

- `mod.rs`: list, add, edit, delete, move.
- `address.rs`: parses and checks `host[:port]`.
- `ping.rs`: Server List Ping (MOTD, players, latency, 3 s timeout); talks to the server itself.

Commands are in `../commands/servers.rs`. Joining is `instance_launch(id, join_server)`.
