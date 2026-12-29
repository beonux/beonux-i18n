# Contributing to beonux-i18n

1. Branch from `main` as `feat/v<next-version>` (never commit directly to `main`).
2. Run `make test` and `make coverage` locally and ensure all checks pass.
3. Add no unapproved third-party dependencies.
4. Open a pull request against `main`.

## A word

Propose one French form, say where people meet it, and name another system that uses it. Put it under `[whole]` in `terms/fr.txt` when it is a text of its own, or under `[inside]` when it must hold inside a sentence too.

## A rule

Write the test first in `tests/check.rs`: a right text that passes and a wrong one that does not. Then run the check over the texts of every Beonux repository and look at each new finding.

## Typography

Write command output as plain terminal text. Use Beonux Sans in illustrated release notes. [Beonux typography standard](https://github.com/beonux/beonux-fonts/blob/feat/v0.0.1/docs/TYPOGRAPHY.md).
