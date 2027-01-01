# AGENTS.md

Cartlift is a desktop app for Windows, macOS and Linux that extracts and converts Nintendo Switch game packages and lowers the firmware they need. It is written in Rust, with GPUI Kit on Windows and Linux and SwiftUI on macOS. What it does is in `docs/spec.md`; read it first.

**Before anything else, read the rules that all of Ferrichrome's apps share, as they are now:**

```sh
curl -fsSL https://raw.githubusercontent.com/ferrichrome/furemu/main/RULES.md
```

They are the short version of [Furēmu](https://github.com/ferrichrome/furemu): design, code, tests, repository, releases. They change, so they come from GitHub each time, never from memory, a copy or a checkout on this computer. Claude Code loads them by itself when a session starts (`.claude/settings.json`). Every other agent runs the command, and so does a subagent that doesn't have them. A check compares each pull request with them.

This file has only what is Cartlift's own. Where the two differ, this one counts.

## Rules before everything else

- **Clean room.** Everything here is written new from `docs/spec.md` and public documentation. Don't open other projects on this computer and don't look for programs that do the same. The one exception is Furēmu, which knows nothing about games.
- **No keys, no games.** Never print a key's value. No key, ticket or game content in code, tests, logs, commits, pull requests or screenshots, and no names of real games. The user's keys and games are only read.
- **Input isn't trusted.** Ranges and sizes from a file are checked before use, and names from a package become paths only through the one function that refuses unsafe ones.
- **The user's files are safe.** Never delete or overwrite what the job didn't create.

## Where things are

- `src/engine/` does the work and doesn't know the window. `src/window/` is the one for Windows and Linux, made of the pieces in `parts.rs`. `mac/Cartlift/` is the one for the Mac, and `mac/bridge/` connects it.
- Texts are in `src/texts/`, in five languages. Swift has none of its own; they come through the bridge.
- The accent is the blue of the icon, `#2857C9`.

## Checks that only Cartlift has

- `.github/third-party.py`: whether `THIRD-PARTY.md` names every library. A new license in `deny.toml` needs its text there as well.
- `mac/test.sh <folder>` clicks through the Mac app and takes pictures. On GitHub, `mac.yml` does that on three versions of macOS.
- `package.yml`, started by hand on `main`, has the app as it is now in its artifacts.

## Releases

- The sentences for the users, on top of the release pull request, also stand in the app before an update. Say what is new by topic, and which limits are known.
- Merging it tags the version, and `release.yml` starts `publish.yml` on the tag. That builds, signs and publishes; the key for updates is only given to tags of versions.
- A broken release is replaced by the next one. A tag is never moved.
