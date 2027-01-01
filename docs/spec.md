# Cartlift: what it is and does

Cartlift is a desktop app for Windows, macOS and Linux that takes Nintendo Switch game packages apart, converts them between containers, and lowers the firmware they need. It is written in Rust, with a window in GPUI Kit on Windows and Linux and one in SwiftUI on macOS. It is one file without a command line: an exe on Windows, an AppImage on Linux, a disk image with an app on macOS. For Windows there is an installer as well, and for Arch Linux a package.

This document says what the app does and which facts about file formats it needs. Names, structure, wording and algorithms are up to whoever builds it.

## Ground rules for building it

This is a clean-room project. Everything is written new from this document and public documentation.

- Look only at this folder, at the public sources named here, and at the source of the libraries that are used (`~/.cargo/registry`). Do not open any other project on this computer except [Furēmu](https://github.com/ferrichrome/furemu), which knows nothing about games, and do not search the web or the disk for existing programs that do the same.
- Libraries are used as dependencies, not copied from.
- Texts, comments and documentation are your own words.

## Public sources

- NCA, NACP, CNMT, ticket, PFS0/HFS0, XCI, RomFS: the pages of <https://switchbrew.org/wiki/> (`NCA`, `NACP`, `CNMT`, `Ticket`, `NCM_services`, `XCI`, `RomFS`).
- NCZ: the format section in the README of <https://github.com/nicoboss/nsz>.
- NX and NUP: <https://github.com/fab918/nxformat> at tag `V1.0.4`: its `docs/` and the crate `nxformat-packer`, which reads both and writes NX.
- The crate `libhac` 0.1.3 and its documentation.

## Libraries

- `gpui-kit` 1 for the window. Read its source before using an interface; it is new.
- `libhac` pinned to `=0.1.3`, **without** its feature `ncz`: that pins a `zstd-sys` which clashes with nxformat's. It covers `prod.keys`, tickets, PFS0, HFS0, XCI, RomFS tables, cnmt and basic crypto. Its own `Nca` type hides the raw header and can't apply updates or read sparse sections, so the NCA layer is ours.
- `nxformat-packer` from the Git repository above, tag `V1.0.4`. Its `cli::run(args, sink, cancel)` runs the commands of its tool in this process, and `CancellationToken` stops them.
- `zstd` with `zstdmt`, `aes`, `sha2` 0.10, `lz4_flex`, `miniz_oxide`, `rfd` (GPUI's file dialog has no type filter), `serde`, `serde_json`, `windows-sys`.

## Jobs

There are three kinds: extract, convert, lower the firmware. One runs at a time, on its own thread, and can be canceled at any moment (it notices within a few MiB or one file). A job tells how far it is over the whole of its work, what it is doing, a log, and what went wrong with single parts. It ends as done, done with problems, failed (with the reason) or cancelled.

- A part that fails doesn't stop the others. A full disk stops the job.
- Work that wrote nothing at all is a failure.
- A result file takes the place of an older one only once it is complete. An unfinished one disappears, and a file that the job didn't create is never removed or overwritten by its temporary files, even if a browser's download happens to have a similar name.
- No result replaces a file that is itself an input of the same job. Two inputs that would give the same name get different ones.
- Temporary folders are gone afterwards, whatever the end.
- Error texts name the file they are about.

### Extracting

Input: any number of NSP, NSZ, XCI, XCZ, NUP and NX files, in any order, of one or several games. A file may hold a game, its updates and its DLC together, or one of them. The same file given twice counts once.

Which NCA belongs to what is said by the cnmt files inside: type (application, patch, add-on), title ID, version and the IDs of their NCAs. If there is none, the NCAs decide: a program whose sections patch another one is an update.

Output, below the chosen folder:

```
<title ID, 16 upper-case hex digits>/
  exefs/            files of the program's code section
  romfs/            files of the program's data section
  control/          files of the control NCA (control.nacp and icons)
  info.txt          name, publisher, version and title ID, UTF-8
  dlc/<title ID>/   files of the add-on's data section
```

- Several updates: the newest counts. Its ExeFS is complete and replaces the game's. Its RomFS is usually a patch on the game's and gives the merged content; if it is complete by itself, it is used alone, and if there is none, the game's stays. Control data is the newest.
- An update without its game gives ExeFS and control data. That the RomFS is missing is told as a problem.
- Of several versions of a DLC the newest counts. The game of an add-on is in its cnmt; without one it is `(ID - 0x1000)` with the low 12 bits cleared.
- The user chooses among ExeFS, RomFS, control data and DLC.
- Names inside packages are not trusted: nothing may be written outside the output folder, and names that Windows can't have (`..`, `a:b`, `CON`, ending in a dot …) are skipped and told. Two names that differ only in case are one file on Windows; the later one counts, and it is told. These rules are the same on every system, so that results can be copied from one to another.
- A half-written file doesn't keep its name.
- Games have up to several hundred thousand small files. Write them with several threads.
- A NUP is decrypted already and needs no keys. For each file of the RomFS the newest title that has it counts, also across several NUPs, and regardless of case.
- An NX is unpacked as a whole into a new folder named after it, with base, updates and DLC side by side as nxformat does it.

An NCZ can't be read at random positions when it is one zstd stream, so it is unpacked to a temporary file first. Work saved: that file can stay decrypted and be read as such, as long as the section list of the NCZ covers it without gaps.

### Converting

| To | From |
|---|---|
| NSP | NSP, NSZ, XCI, XCZ |
| NSZ | NSP, NSZ, XCI, XCZ, with a zstd level from 1 to 22 (18 unless chosen otherwise) |
| NUP | a folder with an extracted game, NX |
| NX | a folder with an extracted game, NUP |

- The result keeps the input's name with the new ending.
- NSP and NSZ are a PFS0 with the NCAs, then tickets, certificates and whatever else was inside, all unchanged. From XCI it is the `secure` partition.
- To NSP, every NCZ becomes the NCA it was, byte for byte. To NSZ, an NCA becomes an NCZ if all its sections are plain or AES-CTR; meta NCAs, updates and anything unusual stay as they are.
- A folder is either one game (`exefs/`, `romfs/`) or `base/`, `updates/<version>/`, `dlc/<ID>/<version>/`, each with `exefs/` and/or `romfs/`. The title ID is in `exefs/main.npdm`. DLC in Cartlift's own layout (`dlc/<ID>/` directly) counts as version 0.
- An NX is verified before it counts as done. nxformat's importer refuses many Switch 2 programs in a folder but takes them from a NUP, so a folder becomes an uncompressed temporary NUP first.
- The output may not be inside the folder that is packed. If the disk clearly can't hold the result, the job doesn't start.

### Lowering the firmware

Input: NSP, NSZ, XCI, XCZ. Output: an NSP that an older firmware accepts. The user picks the firmware; each stands for a key generation:

0: 1.0.0, 1: 1.0.0, 2: 3.0.0, 3: 3.0.1, 4: 4.0.0, 5: 5.0.0, 6: 6.0.0, 7: 6.2.0, 8: 7.0.0, 9: 8.1.0, 10: 9.0.0, 11: 9.1.0, 12: 12.1.0, 13: 13.0.0, 14: 14.0.0, 15: 15.0.0, 16: 16.0.0, 17: 17.0.0, 18: 18.0.0, 19: 19.0.0, 20: 20.0.0. (Generations 0 and 1 use the same keys: offer it once.)

For every NCA3 of a newer generation, or with a rights ID:

- Its content keys stay the same, so its content does. They are encrypted anew with the key area key of the older generation and stand in the key area. An NCA with a title key has that key in all four places.
- The rights ID becomes zero; tickets and certificates are left out of the result if any NCA lost its rights ID.
- The generation is written in both header fields: the old one (0x206) can only say up to 2, the new one (0x220) says the rest and is 0 for generations below 3.
- Nothing else in the header changes. Its signature is wrong afterwards; the console needs patches that ignore it, which the app says.

The NCA's ID is the first half of its SHA-256, so its name changes. In the cnmt, hash and ID of each changed NCA are corrected. If the user wants (default), the required system version of applications and patches is lowered to the chosen firmware, never raised. Then the hashes above the cnmt are made right again: hash table, master hash, section hash. The meta NCA is named by its new hash. `*.cnmt.xml` files would be wrong and are left out. Everything else is copied.

A firmware whose key area keys are missing in `prod.keys` can't be chosen.

## Facts about the formats

Little-endian unless said otherwise. The public sources have the rest.

**NCA3 header:** 0xC00 bytes, AES-128-XTS with `header_key`, sectors of 0x200, the sector number big-endian as tweak. (NCA2 is the same, except that each of the four section headers from 0x400 on is encrypted as sector 0.) 0x200 magic; 0x205 content type (0 program, 1 meta, 2 control, 3 manual, 4 data, 5 public data); 0x206 and 0x220 key generation, of which the larger counts; 0x207 which key area key (0 application, 1 ocean, 2 system); 0x210 title ID; 0x230 rights ID (zero: key area is used); 0x240 four entries of 0x10 with start and end in units of 0x200; 0x280 the SHA-256 of each section header; 0x300 four encrypted keys, the third is for AES-CTR; 0x400 four section headers of 0x200.

The keys of generation `g` have the number `g - 1` in `prod.keys` (0 for generation 0), in hex. A title key is encrypted with `titlekek`.

**Section header:** 0x02 file system (0 RomFS, 1 PFS0); 0x03 hash type (2 SHA-256, 3 integrity); 0x04 encryption (1 none, 2 AES-XTS, 3 AES-CTR, 4 AES-CTR-EX; 5 and 6 are newer forms); 0x08 hash data; 0x100 patch info; 0x140 the upper half of the counter as u64; 0x148 sparse info; 0x178 compression info.
- SHA-256 data: 0x08 master hash, 0x28 block size, 0x30 offset and size of the hash table, 0x40 offset and size of the content. Integrity data: levels of 0x18 from 0x18 on, of which the sixth is the content.
- In a program NCA section 0 is the ExeFS and 1 the RomFS. Elsewhere section 0 is the content.

**AES-CTR:** the counter is the upper half in big-endian, then the offset in the NCA divided by 16 in big-endian.

**Patch info:** 0x100 offset, size and 0x10 header of the indirect table; 0x120 the same for the AES-CTR-EX table. An indirect size other than zero makes the section a patch. AES-CTR-EX covers the data before the indirect table; its entries give the generation, which replaces the lower 32 bits of the counter's upper half (big-endian bytes 4 to 7). The tables themselves use the section's plain counter.

**Tables** are bucket trees: header `BKTR`, version, entry count. Nodes of 0x4000 with a 0x10 header (index, count, end offset as u64). First the offset nodes, then the entry nodes. With more entry nodes than one offset node can list (0x7FE), there is a second level. Entries start with their offset, strictly rising from 0.
- Indirect, 0x14 bytes: virtual offset, physical offset, source (0 the game's section, 1 the update's).
- AES-CTR-EX, 0x10: offset, a byte that is 1 if the range isn't encrypted, generation at 0x0C.
- Compressed, 0x18: virtual offset, physical offset, type at 0x10 (0 stored, 1 zeros, 3 LZ4 block), physical size at 0x14.

**Compression info:** 0x178 offset, size and header of the table, inside the content level.

**Sparse info:** 0x148 offset, size and header of the table, 0x168 where the stored parts begin in the NCA, 0x170 generation (u16, zero: not sparse). Table entries are indirect ones; source 1 stands for what is missing and reads as zeros before decryption. The offset of the table counts from where the stored parts begin. It is encrypted with the counter whose lower 32 bits of the upper half are `generation << 16`. Decryption of the content goes by virtual offsets.

**NACP:** 16 entries of 0x300 (name 0x200, publisher 0x100), version text at 0x3060. If the byte at 0x3215 is 1, the first 0x3000 bytes are instead a u16 size and that many bytes of raw deflate, which give 32 entries. Any other value than 0 and 1: unknown.

**Trust nothing from a file:** check ranges before reading, don't allocate what a file merely claims, and end every loop. A broken file is an error with a sentence a person understands, never a crash.

## Keys

`prod.keys` and optionally `title.keys` (`rights ID = key`) from the user's console. Tickets inside a package bring title keys, too. If a key is missing, the error names it. A `title.keys` that is gone is as good as none.

On the first start the app looks beside the program and where the table below says. Keys are only read. Their values never appear anywhere: not in a log, an error, a test or a debug output.

## The window

It follows [Furēmu](https://github.com/ferrichrome/furemu), the design system of Ferrichrome's apps: its look, behavior and words. This section says what is Cartlift's own, and the sizes that a test holds up.

980 × 680, at least 880 × 560 (more if the text size of the system is larger). GPUI Kit's title bar with the icon (`assets/title.png`) and the name is one frame with the sidebar, which has Extract, Convert, Firmware, and Settings at the bottom. The page is a sheet that lies on this frame, with a round corner at the top left. At its foot, on every page, is the running or last job.

**Look:** calm and exact. Neutral surfaces, one accent (cobalt blue) for the main button, the chosen page and progress. Green, amber and red only mean done, problem and failed. Colors come from `themes/cartlift.json` through the theme, in light and dark. No gradients, glows or decoration, and a shadow only below what floats. A 4 px grid. Everything from GPUI Kit where it has it. Paths, IDs and the log are monospaced. Text has a contrast of 4.5:1. All sizes grow with the text size that is set in Windows. The pieces of the pages are in `src/window/parts.rs`, and debug builds have a page that shows all of them.

**Pages with files** begin alike: the name, how much is on the list, "Remove all" and "Choose files". Files can be dropped anywhere on the page; while they are held over it, its ground and the edge of the empty area say so. At the lower right is the main button, with the folder for the results and the free space beside it. If it can't be pressed, the page says why.

**Undo:** removing a file, or all of them, happens at once, without a question. A sentence at the lower edge says so and offers "Undo" for 8 seconds, longer while the pointer or the focus is on it. The files go back to where they were, and what was added meanwhile stays. It floats above the page, never above its foot or the job. A job closes the way back to the list that it works on. Letting go of `title.keys` can be undone in the same way.

**Extract:** empty, it is one large area to drop files on, with a button to choose them. With files, there is a card for each game: icon, name, title ID, version, and a row each for game, update (with its version) and DLC (with their number) with the file it comes from. A file is named once and removed with one button; further rows say that it is the same file. Below: what to extract, the output folder, about how much space it takes and how much is free, and the start button. What can't be had is disabled and says why. In a low window, and while the log is open, the choices scroll along with the files. A file that can't be read stands there with the reason, in red unless only the keys are missing, which the page explains once; an NX stands there by its name. While files are being read, a skeleton shows after 200 ms.

**Convert:** the target (NSP, NSZ, NUP, NX), the level only for NSZ, the files with their state, the output folder, the start button. A file that doesn't fit the target says so before the start, and one whose result replaces a file says which.

**Firmware:** what it does and its limits (needs signature patches, a game may still crash, not tried on a console) under one warning sign, the firmware, whether to lower the required version, the files, the output folder, the start button.

**Settings:** the key files with what they are good for ("up to firmware …") and a button to choose or change them, the language, the appearance (like the system, light, dark), motion (like the system, on, off), updates with the version. Changes count at once.

**Motion:** what moves only shows where something went, for 200 ms at most. Without motion everything is there or gone at once.

**The job bar:** step, percent, bar, cancel, and the log on demand. Afterwards the result in one line, the first problems, a button to open the output folder, and one to close it. No message boxes. Closing the window during a job asks first; then the job is stopped, cleans up, and the app ends.

**Keys:**

| Key | Does |
|---|---|
| Ctrl+O | choose files for the page |
| Ctrl+Z | undo, as long as the sentence at the lower edge can be seen |
| Ctrl+1, 2, 3 | Extract, Convert, Firmware |
| Ctrl+, | Settings |
| Escape | closes what is open, one thing at a time: a menu or a question, the sentence at the lower edge, the log. The result of a job stays until somebody closes it. |

The tooltip of a control names its key.

**Always:** the window never waits for a disk. Every control works with the keyboard; one with only an icon has a label and a tooltip. If the thing that has the focus goes away, the keys go on working. A screen reader finds the headings, and hears when a job has ended or something was removed. While a list is being worked through, it can't be changed. Names from games are shown only if they are real text, in one line.

**Languages:** English, German, French, Spanish and Japanese, complete, with the language of the system on the first start. A text that is missing in one language must not compile. Write them as a native speaker would for people who aren't technical: short, plain, no jargon where it can be avoided.

**Settings file:** `settings.json`. A missing or broken one means defaults. Output folders start out as `Cartlift/Extracted`, `Converted` and `Patched` in the user's documents folder.

## Updates

- Once a day at the start, unless that is turned off, the app fetches `update.txt` of the newest release. A beta fetches the one of the newest release or beta. The request carries no version and nothing about the user.
- The first line is an Ed25519 signature in hex over all bytes after it. The rest is JSON with the version and, for each system, the name, size and SHA-256 of its package. The public key is in `assets/update-key.txt`. Fields and systems that aren't known are ignored; a system that isn't listed has no update.
- A newer version is a quiet note in the sidebar, which stays until it is installed. A check that nobody asked for fails without a word.
- On a click the package is fetched beside the program, compared with size and SHA-256, started once with `--version`, and swapped with the running program, which becomes `~cartlift-old.tmp`. Whatever fails, the old version stays. When the new one has its window, it removes the old one.
- Updates and jobs keep out of each other's way.
- Closing the window stops a download, and waits for a swap that has begun.
- The installer for Windows puts Cartlift into the user's own folder (`%LOCALAPPDATA%\Programs\Cartlift`) without the rights of an administrator, so updates work there as well. Uninstalling keeps the settings and whatever else is in that folder.
- The package for Arch Linux belongs to pacman. Cartlift tells about a newer version, but doesn't replace itself.
- An AppImage only counts as ours if the running program is inside of it, because its variables are inherited.

## The Mac app

It is in `mac/` and does the same with the same words, in the way of the Mac. Where this section says nothing, "The window" counts.

- Only controls, materials, symbols and colors of the system. Swift has no text of its own; `Texts` has all of them, and `Texts::mac` those that only the Mac needs.
- One window with a sidebar for the three pages and a toolbar with "Add Files…" and the main button. Closing it ends the app; during a job it asks first, like quitting.
- Settings (⌘,) have a window of their own with the key files and updates. The language is chosen in macOS for each app, light and dark for the whole system.
- Files can be dropped on the page and on the icon in the Dock, or opened with "Open With". Folders for results start out in Downloads, because the documents folder is often in iCloud.
- The icon in the Dock shows how far a job is.
- `mac/bridge` hands over finished sentences and is the only thing that Swift knows of Rust.
- Sparkle does the updates, with the same key as the others. The feed is `appcast.xml` in the release, for betas on the branch `updates`.
- Without an Apple account the app has a signature that names nobody. The user allows the first start in the system settings.
- `mac/homebrew/` has the cask and what belongs into the repository of the tap.

## What differs between systems

Folders, language, text size, free space and error numbers are in `src/system/`.

| | Windows | Linux | macOS |
|---|---|---|---|
| Settings | `%APPDATA%\Cartlift` | `$XDG_CONFIG_HOME/cartlift`, usually `~/.config/cartlift` | `~/Library/Application Support/Cartlift` |
| Keys, besides those beside the program | `%USERPROFILE%\.switch`, `%APPDATA%\eden\keys` | `~/.switch`, `$XDG_DATA_HOME/eden/keys`, usually `~/.local/share/eden/keys` | `~/.switch`, `~/Library/Application Support/eden/keys`, `~/.local/share/eden/keys` |
| Results | documents, as Windows says | documents, as `user-dirs.dirs` says | Downloads |
| Text size | "Text size" in the accessibility settings | always 100 % | macOS does it itself |
| Language | Windows' display language | `LANGUAGE`, `LC_ALL`, `LC_MESSAGES`, `LANG` | what macOS chose for the app |

- On Linux two chosen files whose names differ only in case are two files. "No result replaces an input" still compares without regard to case, because not every disk does.
- The close button in the title bar on Linux is ours and asks during a job, like the one of the system.
- The AppImage runs with glibc 2.35 and newer, and brings `libxkbcommon` and `libxcb-xkb` along.

## Tests

- Unit tests beside the code, on tiny packages built in code with invented keys. No real key, ticket or game content in the repository.
- Window tests with `#[gpui_kit::test]` (`TESTING.md` in the `gpui-kit` crate). In test modules import names one by one: a glob import brings in a `test` that breaks `#[test]`.
- Every page is drawn in the smallest window in all five languages, and nothing may reach out of it. Another test reads all colors that lie on each other from the theme, in light and dark, and measures their contrast.
- To look at the window without a hand on the mouse, build with `--features driver`; `GPUI_KIT_DRIVER=stdin` takes commands. `CARTLIFT_FILES` names the files that are dropped, and `CARTLIFT_HOME` a folder for the settings, so that a script never touches the user's own settings and keys. Invented games come from `write_demo_files` in `src/engine/fixture/demo.rs`.
- One ignored test with real games: it extracts the files of a folder and compares every path, size and SHA-256 with a list (`<sha256> <size> <path>` per line). The lists are in `_local/`, which isn't in git.
