# Furēmu

This app always follows [Furēmu](https://github.com/Mindus1/furemu), version 0.1.0. <!-- x-release-please-version --> That goes for the look, the behavior, the words, the code, the tests, the repository and the releases.

This page is what all its apps have in common, in short. It is copied from Furēmu and never changed here. What is only true for this app stands in its `CLAUDE.md` or `AGENTS.md`, and where the two differ, that one counts.

## Read first

The chapters settle everything. This page has only what goes wrong most often. They are in `../Furemu/docs/` if Furēmu lies beside the main checkout, else [on GitHub](https://github.com/Mindus1/furemu/tree/main/docs). Read the ones that fit before the first change of a kind:

| Before changing | Read |
|---|---|
| anything that can be seen | `design/principles.md`, `design/layout.md`, `design/components.md` |
| colors, sizes, icons, motion | `design/color.md`, `design/type-and-space.md`, `design/icons.md`, `design/motion.md` |
| what a control does, slow work, errors, keys | `design/behavior.md` |
| words that somebody reads | `design/writing.md` |
| something for one system, the Mac app, or a web app | `design/platforms.md` |
| code and tests | `engineering/code.md`, `engineering/testing.md` |
| files from outside, programs, the net, keys | `engineering/security.md` |
| workflows, packages, the repository | `engineering/ci.md`, `engineering/packaging.md`, `engineering/repository.md` |
| branches, titles, a release | `engineering/workflow.md`, `engineering/versioning.md` |

Need something it has no rule for? Look how `starter/` does it, then decide in its spirit. If another app will need it too, say that it belongs into Furēmu.

## Skills

Install what is missing: [superpowers](https://github.com/obra/superpowers) for tests first, debugging and checks before "done", [unslop](https://github.com/heydamir/unslop) for new screens, [humanizer](https://github.com/blader/humanizer) for new texts. The last two get only what is new.

## Commands of a desktop app

```sh
cargo run
cargo nextest run
cargo clippy --all-targets -- -D warnings
cargo fmt
./check.sh            # everything CI checks, before a pull request
./check.sh coverage   # how many lines the tests reach
cargo deny --workspace check   # weaknesses, licenses and origins of the libraries
```

Packages: `windows/build.sh`, `linux/build.sh` (AppImage), `linux/arch/build.sh` and, with a Mac app, `mac/build.sh`, each with `<version> <folder>`. The `check` script beside each one tries what it made.

## Code

- The least code that does it. No options, traits or helpers for a need nobody has yet. The standard library, the kit and what is there already come before something new.
- Small functions, names that say what they mean, decisions apart from input and output. What the app does knows no window, and what differs between systems is in one place.
- Comments say why. None that repeats the code, no banners, no steps of a plan. Dead code is deleted.
- A bug is fixed where it comes from, and a test that fails without the fix stays.
- GPUI: the UI thread never waits (`background_spawn`), a dropped `Task` is cancelled, `render` changes nothing. `gpui-kit` stays on an exact version; read its source instead of guessing.
- A file is written under a temporary name, then renamed.

## Design

- Title bar and sidebar are one solid frame, the page is a sheet on it. One accent, the color of the icon; everything else is neutral.
- Colors come from `themes/`, lengths and shared pieces from one file. A page never makes its own.
- One main button per page. Take the kit's component wherever it has one.
- What can be undone is done at once and offers "Undo". Slow work says what it does and how far it is, and can be cancelled. An error says what helps, where it happened.
- Everything works by keyboard and with a screen reader. An icon without words has a label and a tooltip.
- Sentence case, buttons are verbs, plain words. Every text is there in every language; a missing one doesn't compile.
- After a change, look at the whole page: light and dark, empty and full, the smallest window, the longest language. Then [the checklist](https://github.com/Mindus1/furemu/blob/main/docs/design/checklist.md).

## Branches and releases

- Only `main`, and it can be released at any time. Short branches, each merged through a pull request that is squashed. Never push to `main`, never use `--no-verify`. Once per clone: `git config core.hooksPath .githooks`.
- The title of a pull request is a Conventional Commit for somebody who uses the app: `fix: a damaged file no longer stops the others`. The version and the changelog come from it: `feat` raises the minor version; `fix`, `perf`, `revert` and `deps` the patch version; `!` the major one, before 1.0 the minor one. `docs`, `refactor`, `style`, `test`, `build`, `ci` and `chore` raise nothing. Nobody edits versions or `CHANGELOG.md` by hand.
- Release Please keeps a pull request open with the next release. Merging it is the release. Write a few sentences for the users below its heading first, as the last thing before the merge.
- No commit, pull request or changelog names an AI tool. No secrets and nothing of the user's in them.

## Working here

- The user decides about pushing, opening and merging pull requests, releases, whatever costs money or is sent to somebody, new dependencies, and files outside of the repository.
- Find the cause of a problem before changing anything.
- Answer concisely, and say honestly what wasn't checked.
- Don't ask what the app's own guide, Furēmu or a sensible default settles.
