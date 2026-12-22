# Changes

Written for the people who use Cartlift. The section of a version becomes the text of its release.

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
