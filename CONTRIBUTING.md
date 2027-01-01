# Contributing

- **Something doesn't work, or you have an idea:** [open an issue](https://github.com/ferrichrome/cartlift/issues/new/choose).
- **A security problem:** report it privately, see [SECURITY.md](SECURITY.md).
- **Games and keys** are never part of an issue, a pull request, a test or a picture. Not as files, not as links, not as names.
- **A larger change:** open an issue first, so the direction is clear before you put work into it.

## Working on the code

You need [Rust](https://rustup.rs), and on Windows the C++ build tools of Visual Studio. On Ubuntu:

```sh
sudo apt install build-essential pkg-config libfontconfig-dev libfreetype-dev libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev
```

On a Mac: Xcode 26 or 27 and [XcodeGen](https://github.com/yonaskolb/XcodeGen).

Cartlift is a clean-room project. Everything in it is written from [docs/spec.md](docs/spec.md) and public documentation, so please don't bring in code from other programs that do the same.

`cargo run` starts the app on Windows and Linux, `mac/test.sh <folder>` builds the Mac app and clicks through it. `./check.sh` does what CI does; it needs [cargo-nextest](https://nexte.st). Once per clone:

```sh
git config core.hooksPath .githooks
```

Cartlift follows [Furēmu](https://github.com/ferrichrome/furemu), the design system and handbook it shares with its siblings, as it is on GitHub now. [Its rules in short](https://github.com/ferrichrome/furemu/blob/main/RULES.md) are worth reading first, for people and for agents. A check in every pull request compares the two and says how to take over what has changed.

## Pull requests

1. Cut a branch from `main`.
2. Keep to one change per pull request, with tests for what it changes. Update the documentation when behavior or setup changes.
3. Give the pull request a title in the form below.

Pull requests are squashed into one commit named after their title. The titles follow [Conventional Commits](https://www.conventionalcommits.org), because the changelog and the next version number are made from them:

| Title | For | In the next release |
|---|---|---|
| `feat: …` | something new for the people who use Cartlift | minor version, 1.2.0 to 1.3.0 |
| `fix: …`, `perf: …` | a fix, something faster | patch version, 1.2.0 to 1.2.1 |
| `feat!: …`, `fix!: …` | a change that breaks what worked before | major version, 1.2.0 to 2.0.0 (before 1.0, minor) |
| `revert: …`, `deps: …` | something taken back, an update of something Cartlift ships | patch version |
| `docs: …`, `refactor: …`, `style: …`, `test: …`, `build: …`, `ci: …`, `chore: …` | anything else | nothing, and not in the changelog |

An area in parentheses is optional: `fix(settings): keep the language after a restart`. Write the title for someone who reads the changelog and doesn't know the code.

## AI tools

You may use them, but the work is yours: you have read it, understood it and tested it, and you answer the questions about it.

No commit names an AI tool as author or co-author, and no pull request description says that one generated it. A check refuses pull requests that do. In Claude Code, this in `~/.claude/settings.json` turns such lines off:

```json
{ "attribution": { "commit": "", "pr": "" } }
```

## License

Cartlift is under the [MIT License](LICENSE), and so is what you contribute. A new dependency needs a license that `deny.toml` accepts, and its place in [THIRD-PARTY.md](THIRD-PARTY.md).
