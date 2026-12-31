<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0002: An exception that nobody needs is a fault

- **Status:** Accepted
- **Date:** 2026-12-30
- **Decided by:** The author of the code. The owner confirms it with the signed release

## Context

Sometimes a text breaks a rule for a good reason. A list of such texts grows, and after a year nobody knows which ones still count.

## Decision

A program names its exceptions, each with its rule. The check fails for a text that breaks a rule, and also for an exception that no text needs.

## What follows

- The list never holds more than what is true today.
- Whoever mends a text has to take its exception away as well.
