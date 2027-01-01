# Changes

Written for the people who use Cartlift. Since 0.1.3 it is made from the titles of the pull requests; the releases on GitHub say more.

## [0.2.2](https://github.com/ferrichrome/cartlift/compare/v0.2.1...v0.2.2) (2027-01-01)


### Fixed

* Cartlift looks for updates at its new home ([#31](https://github.com/ferrichrome/cartlift/issues/31)) ([52ebe4d](https://github.com/ferrichrome/cartlift/commit/52ebe4d3378b8dfac1150c1808252fdee663fc74))

## [0.2.1](https://github.com/ferrichrome/cartlift/compare/v0.2.0...v0.2.1) (2026-12-30)


### Dependencies

* update rsa to 0.10, which fixes a known weakness ([#29](https://github.com/ferrichrome/cartlift/issues/29)) ([3b9e7eb](https://github.com/ferrichrome/cartlift/commit/3b9e7eba0dc3227e74dce736a0f488af8cd6a282))

## [0.2.0](https://github.com/ferrichrome/cartlift/compare/v0.1.3...v0.2.0) (2026-12-30)


### Added

* undo, shortcuts and larger text, in a calmer window ([#24](https://github.com/ferrichrome/cartlift/issues/24)) ([b64996d](https://github.com/ferrichrome/cartlift/commit/b64996d40f657bc8bfc7d646ec284deeb3889963))


### Fixed

* no library with a known weakness is in the app on Linux ([f4b9e0f](https://github.com/ferrichrome/cartlift/commit/f4b9e0fe8a6fb666f1441281e501bf3e35bc69ee))
* on Linux, another program can no longer cut Cartlift off from the desktop ([f337463](https://github.com/ferrichrome/cartlift/commit/f3374630d3d3c5d1e10d752b245ea8fa8b32acc0))
* what is under the pointer no longer looks chosen, and large text has room ([f4b9e0f](https://github.com/ferrichrome/cartlift/commit/f4b9e0fe8a6fb666f1441281e501bf3e35bc69ee))
* with the keyboard one sees where one is in the sidebar ([#27](https://github.com/ferrichrome/cartlift/issues/27)) ([b583bd8](https://github.com/ferrichrome/cartlift/commit/b583bd850b76e175daf59899fca20c97572c530b))


### Dependencies

* bump sha2 from 0.10.9 to 0.11.3 ([#20](https://github.com/ferrichrome/cartlift/issues/20)) ([dac6122](https://github.com/ferrichrome/cartlift/commit/dac612287f3c27d59e0b75109637215e4d32ede4))
* bump windows-sys from 0.61.2 to 0.101.0 ([#21](https://github.com/ferrichrome/cartlift/issues/21)) ([1f6ede5](https://github.com/ferrichrome/cartlift/commit/1f6ede5556be2f7669869a2259e87c6bbae96d1a))

## 0.1.3

A small release that makes Cartlift easier to install. The app itself works the same as in 0.1.2.

### An installer for Windows

- Run `Cartlift-v0.1.3-windows-x64-setup.exe`, and Cartlift is in your start menu. It speaks the same five languages as the app and needs no administrator.
- Cartlift still updates itself with one click.
- If you uninstall it, your settings stay, and so do files that you put into its folder.
- The installer isn't signed, so Windows may warn you when you start it.

You don't have to change anything: the ZIP file is still there, and the Cartlift you have updates itself as before. If you want to switch, run the installer and delete your old `Cartlift.exe`. If your key files are beside it, leave them there. Cartlift remembers where they are.

### A package for Arch Linux

- Download `cartlift-0.1.3-1-x86_64.pkg.tar.zst` and install it with `sudo pacman -U <file>`. Cartlift is then in your menu, and in the terminal as `cartlift`.
- This package doesn't update itself. Cartlift tells you when there is a newer version, and you install that one with pacman.

Lowering the firmware still hasn't been tried on a real console.

## 0.1.2

Cartlift comes to the Mac and to Linux, and from now on it can update itself.

### Cartlift for the Mac

- A real Mac app for macOS 15 and newer, on Apple and Intel processors, with everything that the Windows version has.
- Drop files on the window or on the icon in the Dock, which also shows how far a job is.
- macOS refuses to open Cartlift until you allow it once. [How that works](https://github.com/ferrichrome/cartlift#the-first-start-on-a-mac).
- You can also install it with Homebrew: `brew install --cask ferrichrome/cartlift/cartlift`

### Cartlift for Linux

- A single file for 64-bit PCs, an AppImage. It runs on Ubuntu 22.04, Debian 12 and anything newer.

### Updates with one click

- Cartlift asks GitHub once a day whether there is a newer version, and tells you if there is. Nothing is installed until you click.
- Nothing about you, your keys or your games is sent, and you can turn this off in the settings.
- Cartlift refuses updates that don't have its signature. On Windows and Linux it also tries the new version before it replaces the old one.

### Also new

- If you may not write to the folder for the results, Cartlift says so before it starts working.

### Coming from 0.1.1

This is the last time that you replace the program by hand. Unpack the ZIP file and replace your old `Cartlift.exe`. Your settings stay.

Lowering the firmware still hasn't been tried on a real console.

## 0.1.2-beta.2

This beta is there to try out the update itself. The app works the same as in beta.1.

If you have beta.1, open the settings and look for updates, or wait until Cartlift tells you. Your settings stay. If the update doesn't work, please [report it](https://github.com/ferrichrome/cartlift/issues) and say which system you use.

On a Mac, macOS may ask you again for access to your folders.

## 0.1.2-beta.1

A test version of 0.1.2, for people who want to try the Mac app, the Linux version and the updates before everybody else. If something doesn't work, please [report it](https://github.com/ferrichrome/cartlift/issues).

### New on the Mac

- Cartlift is now a Mac app for macOS 15 and newer, on Apple and Intel processors. It has everything that the Windows version has.
- macOS refuses to open it until you allow it once. [How that works](https://github.com/ferrichrome/cartlift#the-first-start-on-a-mac).

### New on Linux

- Cartlift runs on 64-bit PCs with Ubuntu 22.04, Debian 12 and anything newer. It is a single file, an AppImage.

### Updates

- Cartlift asks GitHub once a day whether there is a newer version. Nothing is installed until you click, and you can turn this off in the settings.
- As somebody with a beta, you get the next betas and then 0.1.2 itself.

### Also new

- If you may not write to the folder for the results, Cartlift says so before it starts working.

### Known limits

- The Mac app has mostly been tested by programs that click through it. How it feels in daily use is what this beta is for.
- After an update, macOS may ask you again for access to your folders.
- Lowering the firmware still hasn't been tried on a real console.

## 0.1.1

A small update that makes Cartlift easier to read. Extracting, converting and lowering the firmware work as before.

### Clearer pages

- The Firmware page shows its three limits under one warning sign, so the page is calmer.
- If your keys are missing, the page explains it once. On the Extract page, files no longer repeat it in red.
- In the settings, a key file you haven't chosen yet has a "Choose" button.

### Clearer texts

- If you add only an update, Cartlift now tells you to add the game as well to get its game data.
- Hints and messages are shorter and plainer in all five languages.

### License

Cartlift is now free software under the MIT License. The ZIP file contains the license and a list of the libraries with theirs.

### Updating

Unpack the ZIP file below and replace your old `Cartlift.exe`. Your settings stay. The program isn't signed, so Windows may warn you the first time.

Lowering the firmware still hasn't been tried on a real console.

## 0.1.0

The first version of Cartlift, a Windows program for the Nintendo Switch games you own.

### Extract

- Turns NSP, NSZ, XCI, XCZ, NUP and NX files into plain folders.
- Drop a game with its updates and DLC in any order. The newest update is merged into the game.
- Shows each game with its icon, name and version, and how much space it needs.

### Convert

- NSP, NSZ, XCI and XCZ to NSP or NSZ, with 22 levels of compression.
- Extracted games to NUP or NX, and between the two.
- Compressed files are read again and compared before they count as done.

### Lower the firmware

- Makes a copy of a game that asks for older firmware.
- The console needs signature patches for it, and it hasn't been tried on a real console yet.

### The program

- One file, no installer. Nothing is sent anywhere.
- English, German, French, Spanish and Japanese, in light and dark.
- Your keys and games are only read. Unfinished files are removed, also when you cancel.

### Getting started

Unpack the ZIP file below and start `Cartlift.exe`. You need 64-bit Windows 10 or 11 and the `prod.keys` of your own console; NUP and NX files work without it. The program isn't signed, so Windows may warn you the first time.

### Known limits

- If a game consists of several programs, only the first one is extracted. Cartlift tells you when that happens.
- XCI files and NSZ files made by other programs have only been tested with small invented games.
