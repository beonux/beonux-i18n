// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The one decision behind the spaces of French typography. It needs nothing
//! else, so that Anneal can read this file by itself.

/// Whether `before` may stand before a mark that asks for a space.
///
/// Letters are given as their numbers in Unicode; 0 is the start of the text.
/// Right are the space that does not break, the start, an opening bracket,
/// and another mark, as in `?!`.
pub(crate) const fn may_precede(before: u32) -> bool {
    (before == 0xA0) | (before == 0) | (before == 0x28) | (before == 0x3F) | (before == 0x21)
}
