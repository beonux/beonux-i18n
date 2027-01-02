<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

<p align="center">
  <img src="https://cloudcdn.pro/beonux-icons/v1/logos/beonux-icons.svg" alt="Beonux b logo" width="128" />
</p>

<h1 align="center">beonux-i18n</h1>

<p align="center">
  The words of every Beonux translation, the rules of French typography, and one check for both.
</p>

<p align="center">
  <a href="https://github.com/beonux/beonux-i18n/actions"><img src="https://img.shields.io/github/actions/workflow/status/beonux/beonux-i18n/ci.yml?style=for-the-badge&amp;logo=github" alt="Build" height="28" /></a>
  <a href="https://github.com/beonux/beonux-i18n/tree/main"><img src="https://img.shields.io/badge/source-v0.0.1-fc8d62?style=for-the-badge&amp;logo=github" alt="Source v0.0.1" height="28" /></a>
  <a href="DEVELOPMENT.md"><img src="https://img.shields.io/badge/docs-guide-4349C8?style=for-the-badge&amp;labelColor=555555&amp;logo=readthedocs" alt="Docs" height="28" /></a>
  <a href="https://scorecard.dev/viewer/?uri=github.com/beonux/beonux-i18n"><img src="https://img.shields.io/ossf-scorecard/github.com/beonux/beonux-i18n?style=for-the-badge&amp;label=OpenSSF%20Scorecard&amp;logo=openssf" alt="OpenSSF Scorecard" height="28" /></a>
  <a href="https://www.bestpractices.dev/projects/19064"><img src="https://img.shields.io/cii/percentage/19064?style=for-the-badge&amp;label=OpenSSF%20Best%20Practices&amp;logo=openssf" alt="OpenSSF Best Practices" height="28" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg?style=for-the-badge" alt="License: MIT OR Apache-2.0" height="28" /></a>
  <a href="#requirements"><img src="https://img.shields.io/badge/Rust-1.85-93450a.svg?style=for-the-badge&amp;logo=rust" alt="Rust 1.85 or later" height="28" /></a>
</p>

<p align="center">
  <img src="https://cloudcdn.pro/beonux-shell/v1/images/demo-1200-0.0.1.webp" alt="The Beonux desktop: the launcher and the control centre open, then the colours change from dark to light." width="100%" />
</p>

---

## Contents

**Getting started**

- [Install](#install)
- [Requirements](#requirements)
- [Quick Start](#quick-start)

**The beonux-i18n ecosystem**

- [The beonux-i18n ecosystem](#the-beonux-i18n-ecosystem)

**Reference**

- [Capabilities at a glance](#capabilities-at-a-glance)
- [Ecosystem comparison](#ecosystem-comparison)
- [Benchmarks](#benchmarks)
- [Features](#features)
- [Configuration](#configuration)
- [Examples](#examples)

**Operational**

- [When not to use beonux-i18n](#when-not-to-use-beonux-i18n)
- [Development](#development)
- [Security](#security)
- [Documentation](#documentation)
- [Stability guarantees](#stability-guarantees)
- [License](#license)

---

## Install

```sh
git clone https://github.com/beonux/beonux-i18n.git
cd beonux-i18n
make build
```

The program is then `target/release/beonux-i18n`. `sudo make install` puts it and its manual page under `/usr/local`; [the page for packagers](docs/PACKAGING.md) says more.

---

## Requirements

Rust 1.85 or later, the version of Debian Stable, Git and Make. The program uses no other crates.

---

## Quick Start

Write a file with one text on each line, English first.

```sh
printf 'Displays = Moniteurs\n' > fr.txt
./target/release/beonux-i18n check fr.txt
```

```text
fr.txt:1: word: The word list has Écrans
    Displays
    Moniteurs
1 texts, 1 to repair, 0 without French
```

The program ends with 0 when all is right, and with 1 when there is something to repair. It ends with 2 when a file cannot be read.

---

## The beonux-i18n ecosystem

Start with the [Beonux website](https://beonux.com/) for a tour of the desktop, or read the [USB guide](https://github.com/beonux/beonux-core/blob/main/docs/LIVE-ISO.md) to try it on your computer.

| Component | Purpose | Use case |
| :--- | :--- | :--- |
| [beonux.github.io](https://github.com/beonux/beonux.github.io) | The website, beonux.com. | Discover |
| [beonux-wiki](https://github.com/beonux/beonux-wiki) | The handbook, from the first start to troubleshooting. | Discover |
| [beonux-typography](https://github.com/beonux/beonux-typography) | How Beonux uses type, as a website in English and French. | Discover |
| [beonux-core](https://github.com/beonux/beonux-core) | The system image, its installer and its image tests. | Install |
| [beonux-mac](https://github.com/beonux/beonux-mac) | A Mac app that puts Beonux beside macOS. In preparation. | Install |
| [beonux-iso](https://github.com/beonux/beonux-iso) | The earlier builder of a live USB key. Archived: beonux-core does this now. | Install |
| [beonux-calamares](https://github.com/beonux/beonux-calamares) | The earlier graphical installer. Archived: beonux-core does this now. | Install |
| [beonux-shell](https://github.com/beonux/beonux-shell) | The top bar, dock, launcher, control centre and lock screen. | Desktop |
| [beonux-makiniri](https://github.com/beonux/beonux-makiniri) | The window manager of Beonux, and a Mac app with the same layout. | Desktop |
| [beonux-settings](https://github.com/beonux/beonux-settings) | System Settings, one app for every setting. | Desktop |
| [beonux-ai](https://github.com/beonux/beonux-ai) | The offline assistant, off until you turn it on. | Desktop |
| [beonux-fonts](https://github.com/beonux/beonux-fonts) | Beonux Sans, its terminal cut, and fonts for other languages. | Desktop |
| [beonux-icons](https://github.com/beonux/beonux-icons) | The icons, for light and dark. | Desktop |
| [beonux-wallpapers](https://github.com/beonux/beonux-wallpapers) | The wallpapers, each for light and dark. | Desktop |
| [beonux-plymouth](https://github.com/beonux/beonux-plymouth) | The picture while the computer starts. | Desktop |
| [beonux-common](https://github.com/beonux/beonux-common) | The code that the Beonux apps share. In preparation. | Apps |
| [beonux-preview](https://github.com/beonux/beonux-preview) | Pictures and PDF files. In preparation. | Apps |
| [beonux-video](https://github.com/beonux/beonux-video) | Video Player. In preparation. | Apps |
| [beonux-music](https://github.com/beonux/beonux-music) | Audio Player. In preparation. | Apps |
| [beonux-terminal](https://github.com/beonux/beonux-terminal) | Terminal, for people who type commands. In preparation. | Apps |
| [beonux-calculator](https://github.com/beonux/beonux-calculator) | Calculator, with exact fractions, units and a list of sums. In preparation. | Apps |
| [beonux-app-store](https://github.com/beonux/beonux-app-store) | Apps: find and get what does a task. In preparation. | Apps |
| [beonux-calendar](https://github.com/beonux/beonux-calendar) | Calendar, kept in one file on the computer. In preparation. | Apps |
| [beonux-clock](https://github.com/beonux/beonux-clock) | Clock: world times, alarms, a stopwatch and timers. In preparation. | Apps |
| [beonux-qr](https://github.com/beonux/beonux-qr) | QR codes, as a Rust library. | System |
| [beonux-passkey](https://github.com/beonux/beonux-passkey) | Passkeys kept on the computer. In preparation. | System |
| [beonux-decisions](https://github.com/beonux/beonux-decisions) | The rules for updates and for going back, with their proofs. | System |
| [beonux-upgrade](https://github.com/beonux/beonux-upgrade) | Updates: look for one, try it, keep it or go back. | Maintenance |
| [beonux-recovery](https://github.com/beonux/beonux-recovery) | Tools that repair a computer that does not start. | Maintenance |
| [beonux-press](https://github.com/beonux/beonux-press) | Pictures, artwork and facts for reviewers. | Project |
| [beonux-inventory](https://github.com/beonux/beonux-inventory) | Search everything that Beonux is made of. | System |
| [beonux-i18n](https://github.com/beonux/beonux-i18n) | The words of every translation, their style rules and one check. | Project |
| [.github](https://github.com/beonux/.github) | The page of the organisation and the rules of the community. | Project |

---

## Capabilities at a glance

| Area | Capability | Status |
| :--- | :--- | :--- |
| Words | One French form for each word that people meet in several places | French |
| Style | Spaces, quotation marks, apostrophes, dots, units, blanks and placeholders | French |
| Files | `English = French` on each line, or JSON with contexts | Ready |
| Cities | French names of cities for time zones | French |

---

## Ecosystem comparison

| Project | Start here for | What you get | What you need |
| :--- | :---: | :---: | :---: |
| beonux-i18n | Checking the French of Beonux | Its words and its rules | Rust |
| pofilter | Checking PO files in many languages | General tests | Python |
| LanguageTool | Checking grammar and spelling | Sentences read as language | Java |

See [the comparison](docs/COMPARISON.md) for the limits.

---

## Benchmarks

| Scenario | Result | Environment |
| :--- | ---: | :--- |
| Check a file of 4000 texts | 7.9 ms | Ryzen AI 9 HX 370, 29 December 2026 |

See [every step and how to measure it](docs/BENCHMARKS.md).

---

## Features

### One word for one thing

People meet the same word in the top bar, in System Settings and in the installer. [The word list](terms/fr.txt) gives it one French form. A word under `[whole]` must match when it is a text of its own. A word under `[inside]` must appear inside a sentence too. A name under `[kept]` stays as it is.

### The spaces that French needs

French puts a space before `:`, `;`, `?`, `!` and `%`, and inside `« »`. Beonux writes U+00A0 there, so that a line never begins with the mark. The check leaves `14:30`, `https://`, `%1` and `%H:%M` alone.

### Rules with a proof

Three [Lean proofs](proofs/I18nProofs/) show what the rules find, on a model of the code. [Anneal](proofs/anneal/space/Spec.lean) checks the compiled Rust of the one decision behind the spaces, for every number a `u32` can hold.

---

## Configuration

A text that breaks a rule for a good reason goes into a file of exceptions, as `rule: English text`.

```sh
beonux-i18n check --except exceptions.txt fr.txt
```

An exception that nothing needs any more fails the check.

---

## Examples

```sh
beonux-i18n check languages/fr.txt translations/fr.json
beonux-i18n compare settings.txt shell.json
beonux-i18n city Europe/London
```

`compare` shows each English text that has more than one French form. `city` answers `Londres`.

---

## When not to use beonux-i18n

It does not translate, and it does not know grammar. A sentence can pass every rule and still read badly, so a person reads each text. It knows French only.

---

## Development

```sh
make test
make coverage
```

[The guide](DEVELOPMENT.md) lists every command and what it needs.

---

## Security

The program reads the files you name and writes to the terminal. It opens no network connection and holds no unsafe code. What could go wrong, and what stops it, is in the [threat model](docs/THREAT_MODEL.md). Use the [security policy](SECURITY.md) for vulnerability reports.

---

## Documentation

- [User manual](docs/USER-MANUAL.md): each rule, with an example. Also [in the Beonux handbook](https://docs.beonux.com/manuals/i18n/) from release 0.0.1 on
- [How it is built](docs/ARCHITECTURE.md)
- [Dependencies](docs/DEPENDENCIES.md): what comes from elsewhere, and why
- [Check who signed it](docs/VERIFYING.md): commits, tags and files
- [Decisions](docs/adr/README.md): what was decided, and why
- [Where the city names come from](docs/CITIES.md)
- [Packaging](docs/PACKAGING.md)
- [How to propose a word or a rule](CONTRIBUTING.md)
- [Beonux organisation](https://github.com/beonux)

---

## Stability guarantees

Until the first release, the names of the rules, the output and the library can change. After it, a file of exceptions keeps working within a version.

---

## License

[MIT or Apache 2.0](LICENSE), at your choice. The names in `zones/fr.txt` come from the Unicode CLDR, under the [Unicode License v3](LICENSES/Unicode-3.0.txt).
