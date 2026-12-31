<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0001: Texts stay with their program

- **Status:** Accepted
- **Date:** 2026-12-30
- **Decided by:** The author of the code. The owner confirms it with the signed release

## Context

All translations could lie in one repository. A change of a window would then need two changes in two places, and nobody could see from one of them that the other is missing.

## Decision

Each program keeps its texts beside its code. This repository holds what they share: the word list, the rules of French and the check.

## What follows

- A test of the program fails when a text has no French.
- A new word goes in here first, then every program can use it.
- Somebody who translates has to look into several repositories.
