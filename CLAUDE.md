# CLAUDE.md

Cartlift is a desktop app for Windows, macOS and Linux that extracts and converts Nintendo Switch game packages and lowers the firmware they need. It is written in Rust, with GPUI Kit on Windows and Linux and SwiftUI on macOS. What it does is in `docs/spec.md`; read it first.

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

On Windows, `windows/build.sh <version> <folder>` packs the release build as an installer and `windows/check.ps1 <folder>` tries it and the ZIP file. On Linux, `linux/build.sh <version> <folder>` makes the AppImage, `linux/arch/build.sh <version> <folder>` the package for Arch, and `linux/check.sh <file>` starts either on clean systems. On a Mac, `mac/build.sh <version> <folder>` makes the disk image and `mac/test.sh <folder>` clicks through the app and takes pictures.

## Code

- Small functions, names that say what they mean, decisions apart from input and output. No speculative options or abstractions.
- Comments say why. No banners, no comments that repeat the code.
- The engine doesn't know the window. What differs between systems is in `src/system/`.
- The standard library and existing dependencies come before a new one.
- GPUI: the UI thread never waits (`background_spawn`), a dropped `Task` is cancelled, no state changes in `render`. Register `gpui_kit::assets::AllAssets`, or most icons stay blank.
- Every text the user sees is there in all five languages. Swift has none of its own; they come through `mac/bridge`.
- The Mac app uses only what the system has: no colors, materials or controls of our own.

## Branches

| Branch | Holds | Gets changes from |
|---|---|---|
| `main` | Released versions only | `dev` or `hotfix/*`, merge commit |
| `dev` | The next version, always working | Work branches, squashed |
| `feat/…`, `fix/…`, `docs/…` and so on | One piece of work | Branched from `dev`, deleted after the merge |
| `hotfix/…` | An urgent fix to a release | Branched from `main` |

- Never commit or push directly to `main` or `dev`.
- Work: branch from `dev`, open a pull request to `dev`, squash. Its title becomes the commit message.
- Release: raise the version and write the changelog on `chore/release-X.Y.Z`, merge into `dev`, then open a pull request from `dev` to `main` titled `chore(release): X.Y.Z`. Merge it, never squash, and tag the merge commit with `git tag -a vX.Y.Z -m "Cartlift X.Y.Z"`.
- Hotfix: own version and changelog, merge into `main`, tag, then merge `main` back into `dev`.
- Versions follow SemVer. A published tag is never moved or deleted.
- Push, open or merge pull requests and release only when the user asks.

## Commits

[Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/): `type(scope): what it does`

- Types: `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `build`, `ci`, `chore`, `revert`.
- Scopes are optional: `engine`, `window`, `texts`, `settings`, `release`, `deps`.
- Imperative, lowercase, no period. Aim for 72 characters, 100 at most.
- The body says why, if the title doesn't.
- `!` and a `BREAKING CHANGE:` footer when settings, results or supported files no longer work as before.
- One commit, one thing. No attribution lines, no keys, no names of real games.

Good: `fix(engine): refuse a section that ends past the file`. Bad: `Fixed stuff.`

## Checks on GitHub

- `ci.yml`: format, scripts and workflows first, then clippy and tests on every system. "Format, clippy and tests" sums it up and is what the rules of the branches ask for.
- `libraries.yml`: weaknesses, licenses and origins, by `deny.toml`. A new license there needs its text in `THIRD-PARTY.md`.
- `mac.yml`: the Mac app on three versions of macOS, with pictures as artifacts. `ci.yml` uses it.
- `package.yml`: builds the files of a release and starts them. `release.yml` uses it and only adds the publishing.
- Actions and images are pinned to a commit or digest. Every job has only the permissions it needs and a time limit.

## Guards

Once per clone: `git config core.hooksPath .githooks`. Never use `--no-verify`.
