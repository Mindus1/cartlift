# CLAUDE.md

Cartlift is a desktop app for Windows, macOS and Linux that extracts and converts Nintendo Switch game packages and lowers the firmware they need. It is written in Rust, with GPUI Kit on Windows and Linux and SwiftUI on macOS. What it does is in `docs/spec.md`; read it first.

It follows [Furēmu](https://github.com/Mindus1/furemu) 0.1.0: the look, the workflow and the code. What this file doesn't settle is settled there.

## Rules before everything else

- **Clean room.** Everything here is written new from `docs/spec.md` and public documentation. Don't open other projects on this computer and don't look for programs that do the same. The one exception is Furēmu, which knows nothing about games.
- **No keys, no games.** Never print a key's value. No key, ticket or game content in code, tests, logs, commits or screenshots. The user's keys and games are only read.
- **Input isn't trusted.** Ranges and sizes from a file are checked before use, and names from a package become paths only through the one function that refuses unsafe ones.
- **The user's files are safe.** Never delete or overwrite what the job didn't create.

## Skills

Before UI work or texts, these have to be there; install what is missing.

- [unslop](https://github.com/heydamir/unslop) for the look of new screens
- [humanizer](https://github.com/blader/humanizer) for texts: UI, docs, releases
- [superpowers](https://github.com/obra/superpowers) for tests first, debugging and checks before "done"

## Commands

```sh
cargo run
cargo nextest run
cargo clippy --all-targets -- -D warnings
cargo fmt
./check.sh            # everything CI checks, before a pull request
./check.sh coverage   # line coverage, at least 85 %
.github/third-party.py  # whether THIRD-PARTY.md names every library
```

On Windows, `windows/build.sh <version> <folder>` packs the release build as an installer and `windows/check.ps1 <folder>` tries it and the ZIP file. On Linux, `linux/build.sh <version> <folder>` makes the AppImage, `linux/arch/build.sh <version> <folder>` the package for Arch, and `linux/check.sh <file>` starts either on clean systems. On a Mac, `mac/build.sh <version> <folder>` makes the disk image and `mac/test.sh <folder>` clicks through the app and takes pictures.

## Code

- Small functions, names that say what they mean, decisions apart from input and output. No speculative options or abstractions.
- Comments say why. No banners, no comments that repeat the code.
- The engine doesn't know the window. What differs between systems is in `src/system/`.
- The standard library and existing dependencies come before a new one.
- GPUI: the UI thread never waits (`background_spawn`), a dropped `Task` is cancelled, no state changes in `render`. Register `gpui_kit::assets::AllAssets`, or most icons stay blank.
- Every text the user sees is there in all five languages. Swift has none of its own; they come through `mac/bridge`.
- The Mac app uses only what the system has: no colors, materials or controls of our own.

## Design

- One accent, the blue of the icon (`#2857C9`). Everything else is neutral. Colors come from `themes/cartlift.json`, never from the code; `tools/accent.py` of Furēmu makes the accents in it.
- Pages are made of `src/window/parts.rs`. A new piece goes in there and onto the page with all pieces, not onto a page of its own.
- What can be undone gets "Undo" instead of a question. Slow work can be cancelled and shows how far it is.
- After a UI change, look at the whole page in light and dark, empty and full, in the smallest window and in the longest language.

## Branches and releases

- `main` can be released at any time. Work happens on short branches cut from it, each merged back through a pull request that is squashed. Never push to `main`. Once per clone: `git config core.hooksPath .githooks`. Never use `--no-verify`.
- A pull request's title is a [Conventional Commit](CONTRIBUTING.md#pull-requests), written for whoever reads the changelog: `fix: a damaged file no longer stops the others`. The changelog and the next version come from it. Nobody edits versions or `CHANGELOG.md` by hand.
- Release Please keeps a pull request open with the next release. **Before merging it, write a few nice sentences for the people who use Cartlift into its description**, below the heading with the version: what is new, by topic, and known limits. They become the text of the release and what the app shows before an update. Another merge writes the description anew, so do it last.
- Merging it is the release: `release.yml` tags it and starts `publish.yml` on the tag, which builds, signs and publishes. The key for updates is only given to tags of versions.
- A published tag is never moved or deleted. A broken release is replaced by the next one.
- Push, open or merge pull requests and release only when the user asks.
- No commit and no pull request names an AI tool as author, co-author or generator. No keys and no names of real games in them.

## Checks on GitHub

- `ci.yml`: format, scripts, workflows and licenses first, then clippy, tests and coverage on every system, and the Mac app on three versions of macOS (`mac.yml`), with pictures as artifacts. "CI passed" sums it up and is what the rules of `main` ask for.
- `pull-request.yml`: the title, and that no AI tool is credited.
- `package.yml`: builds the files of a release and starts them. By hand on `main`, its artifacts are the app as it is now.
- `libraries.yml`: once a week, weaknesses that became known since. A new license in `deny.toml` needs its text in `THIRD-PARTY.md`.
- Actions and images are pinned to a commit or digest. Every job has only the permissions it needs and a time limit.
