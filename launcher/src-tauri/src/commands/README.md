# commands

The functions the UI calls with `invoke()`. Keep them thin: check input, call a feature module,
return the result. Register new commands in `../lib.rs`.
