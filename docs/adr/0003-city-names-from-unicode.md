<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0003: City names come from Unicode

- **Status:** Accepted
- **Date:** 2026-12-30
- **Decided by:** The author of the code. The owner confirms it with the signed release

## Context

The clock needs the French names of several hundred cities. Writing them ourselves would bring our own faults.

## Decision

The names come from the Unicode CLDR, at a fixed version, with its licence. [CITIES.md](../CITIES.md) says how they are taken over.

## What follows

- The names are those that phones and other systems use.
- The Unicode licence goes into every package of this program.
