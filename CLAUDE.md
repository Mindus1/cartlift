# CLAUDE.md

Cartlift is a desktop app for Windows in Rust with GPUI Kit that extracts and converts Nintendo Switch game packages and lowers the firmware they need. What it does is in `docs/spec.md`; read it first.

## Rules before everything else

- **Clean room.** Everything here is written new from `docs/spec.md` and public documentation. Don't open other projects on this computer and don't look for programs that do the same.
- **No keys, no games.** Never print a key's value. No key, ticket or game content in code, tests, logs, commits or screenshots. The user's keys and games are only read.
- **Input isn't trusted.** Ranges and sizes from a file are checked before use, and names from a package become paths only through the one function that refuses unsafe ones.
- **The user's files are safe.** Never delete or overwrite what the job didn't create.

## Commands

```powershell
cargo run
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt
cargo build --release
```

## Code

- Small functions, names that say what they mean, decisions apart from input and output. No speculative options or abstractions.
- Comments say why. No banners, no comments that repeat the code.
- The engine doesn't know the window.
- The standard library and existing dependencies come before a new one.
- GPUI: the UI thread never waits (`background_spawn`), a dropped `Task` is cancelled, no state changes in `render`. Register `gpui_kit::assets::AllAssets`, or most icons stay blank.
- Every text the user sees is there in all five languages.
- Commit as the work goes, in small steps with a plain message and no attribution lines. Push and release only when the user asks.
