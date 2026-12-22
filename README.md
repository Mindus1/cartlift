<div align="center">

<img src="assets/icon.svg" width="112" alt="">

# Cartlift

**Take Nintendo Switch game packages apart, convert them, and make copies for older firmware.**

One program for Windows. No installer, no command line, nothing is sent anywhere.

[![CI](https://github.com/Mindus1/cartlift/actions/workflows/ci.yml/badge.svg)](https://github.com/Mindus1/cartlift/actions/workflows/ci.yml)
![Windows 10 and 11](https://img.shields.io/badge/Windows-10%20%7C%2011-2857C9)
![Rust](https://img.shields.io/badge/Rust-1.100-2857C9)
[![MIT License](https://img.shields.io/badge/License-MIT-2857C9)](LICENSE)

[Download](https://github.com/Mindus1/cartlift/releases/latest) · [Getting started](#getting-started) · [Build it yourself](#build-it-yourself)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/extract-dark.png">
  <img src="docs/images/extract-light.png" width="800" alt="The Extract page with a game, its update and two DLC">
</picture>

</div>

- **Extract** a game with its updates and DLC into plain folders. The newest update is merged into the game.
- **Convert** between NSP and NSZ, and between extracted games, NUP and NX.
- **Lower the firmware** that a game asks for.
- **Checked results.** Damaged files are reported, and compressed ones are read again and compared.
- **Your language:** English, German, French, Spanish and Japanese, in light and dark.

> [!IMPORTANT]
> Cartlift is meant for games that you own, with the keys of your own console. It brings no keys and no games.

> [!NOTE]
> **✨ Built entirely with AI.** A person had the idea and set the direction, and AI wrote everything you see here: the code, the tests, the translations and even this page. It was made with care and checked thoroughly, but nothing is perfect. So please keep a copy of the files you love, and use Cartlift at your own risk.

## Getting started

1. Download the ZIP file from the [latest release](https://github.com/Mindus1/cartlift/releases/latest) and unpack it. You need 64-bit Windows 10 or 11.
2. Start `Cartlift.exe`. The program isn't signed, so Windows may warn you the first time.
3. Cartlift looks for your key files beside the program, in `%USERPROFILE%\.switch` and in `%APPDATA%\eden\keys`. If it doesn't find them, choose your `prod.keys` in the settings. A `title.keys` is only needed for games without a ticket.
4. Drop your files onto the window.

NUP and NX files hold decrypted games, so they need no keys.

## Extract

Drop a game, its updates and its DLC onto the page, in one file or in several, in any order. Cartlift reads NSP, NSZ, XCI, XCZ, NUP and NX, and puts together what belongs together. You get a folder named after the title ID:

```
0100ABCD00002000/
├─ exefs/       the program
├─ romfs/       the game data
├─ control/     name and icons
├─ dlc/         a folder for each DLC
└─ info.txt     name, publisher, version and title ID
```

An NX file is always unpacked as a whole, into a folder with its own name.

<details>
<summary><b>Good to know</b></summary>

- An update alone often has no complete game data. Add the game, too.
- Almost everything in an encrypted game is compared with its checksums. A damaged file is reported and left out.
- A name that Windows can't have is skipped and reported.
- If the folder already exists, files with the same name are replaced and all others stay.
- If you cancel, files that were already extracted stay in the folder.
- Some games consist of several programs. Only the first one is extracted, and Cartlift tells you.

</details>

## Convert

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/convert-dark.png">
  <img src="docs/images/convert-light.png" width="700" alt="The Convert page with NSZ chosen and two files">
</picture>

| To | From | What it is |
|---|---|---|
| **NSP** | NSP, NSZ, XCI, XCZ | the usual package, not compressed |
| **NSZ** | NSP, NSZ, XCI, XCZ | the same content, but smaller |
| **NUP** | a folder with an extracted game, NX | an extracted game in a single file |
| **NX** | a folder with an extracted game, NUP | the same, made for reading quickly |

<details>
<summary><b>Good to know</b></summary>

- Turned back into an NSP, every game file from an NSZ is the same as before, byte for byte.
- The compression goes from 1 to 22. Level 18 is a good choice. From 20 on it needs several gigabytes of memory and a lot of time.
- NX files are checked after they are written.
- A result never replaces one of the files you are converting. If the name is taken by one of them, it gets a number.

</details>

## Lower the firmware

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/firmware-dark.png">
  <img src="docs/images/firmware-light.png" width="700" alt="The Firmware page with its warnings, the chosen firmware and two files">
</picture>

A game can ask for newer firmware than your console has. This page makes a copy whose keys an older firmware knows. The game itself stays the same. You can choose any firmware whose keys are in your `prod.keys`.

> [!WARNING]
> - The console needs signature patches, because the copy no longer has a valid signature.
> - A game can still crash if it uses something that the older firmware doesn't have.
> - This hasn't been tried on a real console yet.

## Your files are safe

- Keys and games are only read.
- A result gets its name when it is complete. Unfinished files are removed.
- Cartlift doesn't touch files it didn't create, except when a new result has the same name as an older file. When converting, the page tells you before you start.

If the computer loses power or Cartlift is ended by force, files or folders named `~cartlift-….tmp` can be left behind. You can delete them.

The settings are in `%APPDATA%\Cartlift\settings.json`. Delete the file to start over.

## Build it yourself

With [Rust](https://rustup.rs) and the C++ build tools of Visual Studio:

```powershell
cargo build --release
```

The program is then in `target\release\Cartlift.exe`. `cargo test` runs the tests. They use tiny invented packages and need no keys.

<details>
<summary><b>Making a release</b></summary>

1. On a branch `chore/release-X.Y.Z` from `dev`, set the new `version` in `Cargo.toml`, run `cargo build` so that `Cargo.lock` follows, and describe what is new in [CHANGELOG.md](CHANGELOG.md) under `## ` and the version. Merge it into `dev` through a pull request.
2. Open a pull request from `dev` to `main` with the title `chore(release): X.Y.Z` and merge it with a merge commit.
3. Tag the merge commit on `main` with the same version and push the tag:

   ```powershell
   git tag -a v0.1.0 -m "Cartlift 0.1.0"
   ```

   ```powershell
   git push origin v0.1.0
   ```

GitHub then runs all checks, builds the program and publishes a release with a ZIP file, its checksum and the text from the changelog. A tag that doesn't match `Cargo.toml`, or a version without a text, stops the release. A version like `0.2.0-beta.1` becomes a pre-release.

How the branches work together and how commits are written is in [CLAUDE.md](CLAUDE.md).

</details>

## License

Cartlift is free software under the [MIT License](LICENSE). The libraries it is built with have licenses of their own, which are listed in [THIRD-PARTY.md](THIRD-PARTY.md).

Cartlift has nothing to do with Nintendo. Nintendo Switch is a trademark of Nintendo. The game in the pictures is invented.
