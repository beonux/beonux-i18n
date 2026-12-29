// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The word list: one French form for each word that people meet in several
//! places of Beonux.

use crate::catalog::{split, Entry};
use crate::style::Tell;

/// The French word list, `terms/fr.txt`.
pub const FRENCH: &str = include_str!("../terms/fr.txt");

struct Term<'a> {
    english: &'a str,
    forms: Vec<&'a str>,
}

/// A word list, ready to check with.
#[derive(Default)]
pub struct Words<'a> {
    whole: Vec<Term<'a>>,
    inside: Vec<Term<'a>>,
    kept: Vec<&'a str>,
}

impl Words<'static> {
    /// The list of this crate.
    pub fn french() -> Self {
        Words::read(FRENCH)
    }
}

impl<'a> Words<'a> {
    /// Reads a list. `[whole]` begins the words that are a text of their own,
    /// `[inside]` those that hold inside a sentence too, `[kept]` the names
    /// that stay as they are. ` | ` stands between two right forms.
    pub fn read(list: &'a str) -> Self {
        let mut words = Words::default();
        let mut part = "";
        for line in list
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
        {
            match (line, part) {
                ("[whole]" | "[inside]" | "[kept]", _) => part = line,
                (_, "[kept]") => words.kept.push(line),
                _ => words.add(part, line),
            }
        }
        words
    }

    fn add(&mut self, part: &str, line: &'a str) {
        let Some((english, forms)) = split(line) else {
            return;
        };
        let term = Term {
            english,
            forms: forms.split(" | ").collect(),
        };
        if part == "[inside]" {
            self.inside.push(term);
        } else {
            self.whole.push(term);
        }
    }

    /// Every English word with its French forms, in the order of the list.
    pub fn pairs(&self) -> impl Iterator<Item = (&str, &[&'a str])> {
        self.whole
            .iter()
            .chain(&self.inside)
            .map(|term| (term.english, term.forms.as_slice()))
    }

    /// The names that stay as they are.
    pub fn kept(&self) -> &[&'a str] {
        &self.kept
    }

    pub(crate) fn check(&self, entry: &Entry, tell: &mut Tell) {
        let whole = entry.context.is_none().then_some(entry.english.as_str());
        let mut terms = self.whole.iter().chain(&self.inside);
        match terms.find(|term| whole == Some(term.english)) {
            Some(term) if !term.forms.contains(&entry.french.as_str()) => {
                tell(
                    "word",
                    format!("The word list has {}", term.forms.join(" or ")),
                );
            }
            Some(_) => {}
            None => self.check_inside(entry, tell),
        }
        for name in &self.kept {
            if has(&entry.english, name) && !has(&entry.french, name) {
                tell("name", format!("{name} stays as it is"));
            }
        }
    }

    fn check_inside(&self, entry: &Entry, tell: &mut Tell) {
        for term in self
            .inside
            .iter()
            .filter(|term| names(&entry.english, term.english))
        {
            if !term.forms.iter().any(|form| has(&entry.french, form)) {
                tell(
                    "word",
                    format!("{} is {}", term.english, term.forms.join(" or ")),
                );
            }
        }
    }
}

/// Whether `text` has the English `word`, whose first letter may be small:
/// "the lock screen", but not "the settings of a system".
fn names(text: &str, word: &str) -> bool {
    let (first, rest) = word.split_at(1);
    has(text, word) && (text.contains(word) || text.contains(&(first.to_lowercase() + rest)))
}

/// Whether `text` has `word` as a whole word, in small or capital letters.
fn has(text: &str, word: &str) -> bool {
    let (text, word) = (text.to_lowercase(), word.to_lowercase());
    text.match_indices(&word).any(|(start, _)| {
        !text[..start].ends_with(char::is_alphanumeric)
            && !text[start + word.len()..].starts_with(char::is_alphanumeric)
    })
}
