<div align="center">

<img src="assets/icon.svg" width="112" alt="">

# Cartlift

**Take Nintendo Switch game packages apart, convert them, and make copies for older firmware.**

For Windows, macOS and Linux, without a command line. Your keys and games never leave your computer.

[![CI](https://github.com/Mindus1/cartlift/actions/workflows/ci.yml/badge.svg)](https://github.com/Mindus1/cartlift/actions/workflows/ci.yml)
![Windows 10 and 11](https://img.shields.io/badge/Windows-10%20%7C%2011-2857C9)
![macOS 15 and newer](https://img.shields.io/badge/macOS-15%2B-2857C9)
![Linux x64](https://img.shields.io/badge/Linux-x64-2857C9)
![Rust](https://img.shields.io/badge/Rust-1.100-2857C9)
[![MIT License](https://img.shields.io/badge/License-MIT-2857C9)](LICENSE)

[Download](https://github.com/Mindus1/cartlift/releases/latest) · [Getting started](#getting-started) · [Build it yourself](#build-it-yourself)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/extract-dark.png">
  <img src="docs/images/extract-light.png" width="800" alt="The Extract page with a game, its update and two DLC">
</picture>

</div>

- [Extract](#extract) a game with its updates and DLC into plain folders. The newest update is merged into the game.
- [Convert](#convert) between NSP and NSZ, and between extracted games, NUP and NX.
- [Lower the firmware](#lower-the-firmware) that a game asks for.

Cartlift reports damaged files, and reads compressed ones again to compare them. The window speaks English, German, French, Spanish and Japanese, and comes in light and dark.

> [!IMPORTANT]
> Cartlift is meant for games that you own, with the keys of your own console. It comes without keys or games.

> [!NOTE]
> Cartlift was built entirely with AI. A person had the idea and set the direction, and AI wrote the code and its tests, the translations and this page. It has been checked thoroughly, but it can still have mistakes, so please keep a copy of the files you love. You use Cartlift at your own risk.

## Getting started

1. Download the file for your system from the [latest release](https://github.com/Mindus1/cartlift/releases/latest).
   - **Windows** 10 or 11, 64-bit: run the installer (`-setup.exe`), which needs no administrator, or unpack the ZIP file and start `Cartlift.exe`. The program isn't signed, so Windows may warn you the first time.
   - **macOS** 15 or newer, Apple or Intel: open the disk image and drag Cartlift to your applications. See [the first start on a Mac](#the-first-start-on-a-mac).
   - **Linux**, 64-bit PC: allow the AppImage to run (in its properties, or with `chmod +x`) and start it. It runs on Ubuntu 22.04, Debian 12 and anything newer.
   - **Arch Linux**: download the package (`.pkg.tar.zst`) and install it with `sudo pacman -U <file>`.
2. Cartlift looks for your key files in `.switch` in your user folder and in the `keys` folder of Eden, and on Windows and Linux also beside the program. If it doesn't find them, choose your `prod.keys` in the settings. A `title.keys` is only needed for games without a ticket.
3. Drop your files onto the window.

NUP and NX files hold decrypted games, so they need no keys.

### The first start on a Mac

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/mac-dark.png">
  <img src="docs/images/mac-light.png" width="700" alt="Cartlift on a Mac, with a game, its update and two DLC">
</picture>

Cartlift isn't registered with Apple, so macOS refuses to open it until you allow it:

1. Open Cartlift. macOS tells you that it couldn't check the app. Click **Done**.
2. Open **System Settings > Privacy & Security** and scroll down.
3. Click **Open Anyway** next to Cartlift and confirm.

You only do this once. After an update, macOS may ask you again for access to your folders.

You can also install Cartlift with [Homebrew](https://brew.sh). The first start is the same:

```
brew install --cask mindus1/cartlift/cartlift
```

<details>
<summary>Check that a file really comes from this source</summary>

From 0.1.2 on, GitHub keeps a signed record of how each file of a release was built. With the [GitHub CLI](https://cli.github.com):

```
gh attestation verify <file> --repo Mindus1/cartlift
```

</details>

## Extract

Drop a game, its updates and its DLC onto the page, in one file or in several, in any order. Cartlift reads NSP, NSZ, XCI, XCZ, NUP and NX, and sorts out which files belong to which game. You get a folder named after the title ID:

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
<summary>More about extracting</summary>

- An update alone often has no complete game data. Add the game as well.
- Almost everything in an encrypted game is compared with its checksums. A damaged file is reported and left out.
- A name that Windows can't have is skipped and reported on every system, so you can copy the results to any computer.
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
| NSP | NSP, NSZ, XCI, XCZ | the usual package, not compressed |
| NSZ | NSP, NSZ, XCI, XCZ | the same content, but smaller |
| NUP | a folder with an extracted game, NX | an extracted game in a single file |
| NX | a folder with an extracted game, NUP | the same, made for reading quickly |

<details>
<summary>More about converting</summary>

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

## Updates

Cartlift asks GitHub once a day whether there is a newer version, and tells you if there is. Nothing is installed until you click.

- Nothing about you, your keys or your games is sent. GitHub sees your IP address, as any website does.
- You can turn this off in the settings.
- Cartlift refuses updates that don't have its signature. On Windows and Linux it also starts the new version once before it replaces the old one.
- The package for Arch Linux doesn't replace itself. Cartlift tells you about a newer version, and you install its package with pacman.
- If Cartlift doesn't start after an update on Windows or Linux, look for `~cartlift-old.tmp` beside it. That is the version you had before. Give it the old name back.

## What happens to your files

- Keys and games are only read.
- A result gets its name when it is complete. Unfinished files are removed.
- Cartlift doesn't touch files it didn't create, except when a new result has the same name as an older file. When converting, the page tells you before you start.

If the computer loses power or Cartlift is ended by force, files or folders named `~cartlift-….tmp` can be left behind. You can delete them, once Cartlift starts as usual.

The settings are in `%APPDATA%\Cartlift\settings.json` on Windows, in `~/Library/Application Support/Cartlift/settings.json` on macOS and in `~/.config/cartlift/settings.json` on Linux. Delete the file to start over. Uninstalling Cartlift keeps it.

## Build it yourself

With [Rust](https://rustup.rs) and, on Windows, the C++ build tools of Visual Studio. On Ubuntu: `sudo apt install build-essential pkg-config libxkbcommon-dev libxkbcommon-x11-dev libxcb1-dev libfontconfig-dev libfreetype-dev`

```powershell
cargo build --release
```

The program is then in `target/release`. On Windows, `windows/build.sh <version> <folder>` then packs the installer, in Git Bash. On Arch Linux, `linux/arch/build.sh <version> <folder>` makes the package. The Mac app is made by `mac/build.sh <version> <folder>`, which needs Rust and Xcode 26 or 27. `cargo test` runs the tests. They use tiny invented packages and need no keys.

<details>
<summary>Making a release</summary>

1. On a branch `chore/release-X.Y.Z` from `dev`, set the new `version` in `Cargo.toml`, run `cargo build` so that `Cargo.lock` follows, and describe what is new in [CHANGELOG.md](CHANGELOG.md) under `## ` and the version. Merge it into `dev` through a pull request.
2. Open a pull request from `dev` to `main` with the title `chore(release): X.Y.Z` and merge it with a merge commit.
3. Tag the merge commit on `main` with the same version and push the tag:

   ```powershell
   git tag -a v0.1.0 -m "Cartlift 0.1.0"
   ```

   ```powershell
   git push origin v0.1.0
   ```

GitHub then runs all checks, builds the program, starts it on clean systems and publishes a release with the files for all systems, their checksums and the text from the changelog. To try this without a release, start the workflow [Packages](https://github.com/Mindus1/cartlift/actions/workflows/package.yml) by hand. A tag that doesn't match `Cargo.toml`, or a version without a text, stops the release. A version like `0.2.0-beta.1` becomes a pre-release.

How the branches work together and how commits are written is in [CLAUDE.md](CLAUDE.md).

</details>

## License

Cartlift is free software under the [MIT License](LICENSE). The licenses of its libraries are in [THIRD-PARTY.md](THIRD-PARTY.md).

Cartlift has nothing to do with Nintendo. Nintendo Switch is a trademark of Nintendo. The game in the pictures is invented.
