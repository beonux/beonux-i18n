// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The words of every Beonux translation, the rules of French typography,
//! and one check for both.
//!
//! The texts of a program stay beside its code. This crate holds what the
//! programs share: the word list ([`terms`]), the style rules ([`style`]) and
//! the names of cities for time zones ([`cities`]).
//!
//! ```
//! use beonux_i18n::{catalog, check};
//!
//! let entries = catalog::read("fr.txt", "Displays = Moniteurs\n").unwrap();
//! let found = check(&entries);
//! assert_eq!(found[0].rule, "word");
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod catalog;
pub mod cities;
pub mod cli;
pub mod exceptions;
mod json;
mod space;
pub mod style;
pub mod terms;

use catalog::Entry;

/// Something a person should look at in one translation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// The line of the text in its file.
    pub line: usize,
    /// The short name of the rule, as an exception names it.
    pub rule: &'static str,
    /// The English text.
    pub english: String,
    /// The French text.
    pub french: String,
    /// What is wrong, in one sentence.
    pub why: String,
}

impl Finding {
    /// Whether this is only a remark, which does not make the check fail.
    pub fn is_note(&self) -> bool {
        self.rule == "empty"
    }
}

/// Everything the style rules and the word list find in `entries`.
pub fn check(entries: &[Entry]) -> Vec<Finding> {
    let words = terms::Words::french();
    let mut found = Vec::new();
    for entry in entries {
        let mut tell = |rule: &'static str, why: String| {
            found.push(Finding {
                line: entry.line,
                rule,
                english: entry.english.clone(),
                french: entry.french.clone(),
                why,
            });
        };
        if entry.french.is_empty() {
            tell("empty", "There is no French text.".into());
            continue;
        }
        style::check(entry, &mut tell);
        words.check(entry, &mut tell);
    }
    found
}
