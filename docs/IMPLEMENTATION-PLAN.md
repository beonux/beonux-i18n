<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Plan of beonux-i18n

As of 30 December 2026, for version 0.0.1. Nothing is released yet, but the CI of other Beonux repositories already uses the program, installed from Git.

## Done

| What | Shown by |
| :--- | :--- |
| The rules of French typography | [check.rs](../tests/check.rs), three [Lean proofs](../proofs/I18nProofs/) on a model, `make anneal` on the compiled Rust |
| The word list and the exceptions | [check.rs](../tests/check.rs), [command.rs](../tests/command.rs) |
| Both kinds of files | the fuzz target `read` |
| French names of cities | [CITIES.md](CITIES.md) says how the list was made |
| `make install`, recipes for Arch and Debian, a manual page | `make verify-install`, [PACKAGING.md](PACKAGING.md) |

## Left

| What | Why it is open |
| :--- | :--- |
| Words that the list does not have yet | they come when a program needs them; [CONTRIBUTING.md](../CONTRIBUTING.md) says how |
| A second language | nobody has asked for one, and each has rules of its own |

## What the owner decides

- The release. [release.yml](../.github/workflows/release.yml) builds one on trial; a signed tag makes a draft.
- crates.io. `publish = false` stays in Cargo.toml until the whole family is released together.
