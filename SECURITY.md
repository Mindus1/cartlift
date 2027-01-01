# Security

## Reporting a vulnerability

Please don't open a public issue. Report it privately through [GitHub's security advisories](https://github.com/ferrichrome/cartlift/security/advisories/new), with what it affects, how to reproduce it, and what an attacker gains. A file that shows the problem has to be an invented one, without parts of a real game. You'll get an answer within a week, and a fix in a release as soon as it's ready.

## Supported versions

Only the latest release gets security fixes.

## What Cartlift does with your data

- Keys and games are only read. A key is never shown, logged or sent anywhere.
- What a file says about sizes and names is checked before it is used. A name from a package can't lead out of the folder for the results.
- Once a day Cartlift asks GitHub for the newest version. Nothing about you is sent, and you can turn it off in the settings.
- An update is only installed if it is signed with the project's key. That key is given to one step of the release and to nothing else.
- The settings are in `%APPDATA%\Cartlift` on Windows, `~/Library/Application Support/Cartlift` on macOS and `~/.config/cartlift` on Linux.

Every release has a `SHA256SUMS` file, and GitHub signs where its files were built. `gh attestation verify <file> --repo ferrichrome/cartlift` checks that.
