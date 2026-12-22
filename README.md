# Cartlift

Cartlift takes Nintendo Switch game packages apart, converts them, and makes copies that start on older firmware. It is a single program for Windows: no installer, no command line, nothing is sent anywhere.

It is meant for games that you own, with the keys of your own console. Cartlift brings no keys and no games.

## Getting started

1. Start `Cartlift.exe`. It needs 64-bit Windows 10 or 11.
2. Cartlift looks for your key files beside the program, in `%USERPROFILE%\.switch` and in `%APPDATA%\eden\keys`. If it doesn't find them, choose your `prod.keys` in the settings. A `title.keys` is only needed for games without a ticket.
3. Drop your files onto the window.

NUP and NX files hold decrypted games, so they need no keys.

## Extract

Drop a game, its updates and its DLC onto the page, in one file or in several, in any order. Cartlift puts together what belongs together: the newest update is merged into the game, and the newest version of each DLC is taken.

It reads NSP, NSZ, XCI, XCZ, NUP and NX. You get a folder named after the title ID:

```
0100ABCD00002000/
  exefs/       the program
  romfs/       the game data
  control/     name and icons
  dlc/         a folder for each DLC
  info.txt     name, publisher, version and title ID
```

An NX file is always unpacked as a whole, into a folder with its own name.

Good to know:

- An update alone has no complete game data. Add the game, too.
- Every block of an encrypted game is compared with its checksum. A damaged file is reported and left out.
- A name that Windows can't have is skipped and reported.
- If the folder already exists, files with the same name are replaced and all others stay.
- If you cancel, files that were already extracted stay in the folder.

## Convert

| To | From |
|---|---|
| NSP | NSP, NSZ, XCI, XCZ |
| NSZ | NSP, NSZ, XCI, XCZ |
| NUP | a folder with an extracted game, NX |
| NX | a folder with an extracted game, NUP |

- An NSZ holds the same as the NSP, only compressed. Cartlift reads each compressed part again and compares it before it calls the file done. Turned back into an NSP, every game file in it is the same, byte for byte.
- The compression goes from 1 to 22. Level 18 is a good choice. From 20 on it needs several gigabytes of memory and a lot of time.
- NX files are checked after they are written.
- A result never replaces one of the files you are converting. If the name is taken by one of them, it gets a number.

## Firmware

A game can ask for newer firmware than your console has. This page makes a copy whose keys an older firmware knows. The game itself stays the same.

Please note:

- The console needs signature patches, because the copy no longer has a valid signature.
- A game can still crash if it uses something that the older firmware doesn't have.
- This hasn't been tried on a real console yet.

You can only choose a firmware whose keys are in your `prod.keys`.

## Your files are safe

- Keys and games are only read.
- A result appears under its name when it is complete. Unfinished files are removed.
- Cartlift never deletes or replaces a file it didn't create, except for an older result with the same name. The page tells you before you start.

If the computer loses power or Cartlift is ended by force, files or folders named `~cartlift-….tmp` can be left behind. You can delete them.

## Settings

Cartlift speaks English, German, French, Spanish and Japanese, in light and dark. The settings are in `%APPDATA%\Cartlift\settings.json`. Delete the file to start over.

## Building it yourself

With [Rust](https://rustup.rs) and the C++ build tools of Visual Studio:

```powershell
cargo build --release
```

The program is then in `target\release\Cartlift.exe`.

## Licenses

The libraries in Cartlift and their licenses are listed in [THIRD-PARTY.md](THIRD-PARTY.md).

Cartlift has nothing to do with Nintendo. Nintendo Switch is a trademark of Nintendo.
