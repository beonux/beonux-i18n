# Changelog

All notable changes to this project will be documented in this file.

## [0.0.1] - Unreleased

### Highlights

* **One word list**: the same thing has the same French word in every window of Beonux.
* **French typography**: spaces, quotation marks and capitals are checked in every translation.
* **Exceptions that end**: one that nothing needs any more is a fault, so the list stays short.

### Changes

- Control signs in a text are written out, as `\u{1b}`. Before, a file of translations could give orders to the terminal or write a line of its own into a log.
- `make uninstall` takes away each file by its name, and a folder only when it is empty.
- A release has its list of parts as CycloneDX too, beside SPDX. Tests hold the text of a release, both lists and the form of the pages.
- [COMPARISON.md](docs/COMPARISON.md) has the steps for people who come from another tool.
- CI checks the form of every page.
- A release is described in the layout of the organisation: highlights, changes, checksums. Each package is built, installed,
  used and taken away on Debian, Ubuntu, Fedora and Arch Linux before a release.
- `KEYS.asc` has the owner's keys, and `docs/VERIFYING.md` says how to check a commit, a tag and a file with them.
- bash, fish and zsh offer the options on Tab.
- `docs/DEPENDENCIES.md` gives the reason for each package from elsewhere, and `make dependencies` fails when one has none. A security
  report gets an answer within 14 days.
- The check for functions that are hard to read measures every Rust and Python file that git knows. It had a list of folders.
- Add the French word list of Beonux.
- Add the rules of French typography and one check for files of `English = French` and for JSON.
- Add exceptions, which fail when nothing needs them any more.
- Add French names of cities for time zones, from the Unicode CLDR.
- Let Rust 1.85 build the program, the version of Debian Stable.
- Add a manual with every rule, a manual page, recipes for Arch and Debian, and a release on trial with a list of its parts.
