// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The rules of French typography that Beonux follows.
//!
//! | Rule | What it asks |
//! | :--- | :--- |
//! | `space` | U+00A0 before `: ; ? ! %` and inside `« »` |
//! | `apostrophe` | `’`, never `'` |
//! | `quotes` | `« »`, never `"` |
//! | `dots` | `…`, never three dots |
//! | `unit` | Ko, Mo, Go, To |
//! | `blank` | the same blanks at both ends as the English, none doubled |
//! | `placeholder` | every `{}`, `{*}`, `%1` of the English, as often |

use crate::catalog::Entry;
use crate::space::may_precede;

/// Takes the name of a rule and what is wrong.
pub(crate) type Tell<'a> = dyn FnMut(&'static str, String) + 'a;

const NO_BREAK: char = '\u{A0}';

/// Tells what each rule finds in `entry`.
pub(crate) fn check(entry: &Entry, tell: &mut Tell) {
    space(&entry.french, tell);
    signs(&entry.french, tell);
    unit(&entry.french, tell);
    blank(entry, tell);
    placeholder(entry, tell);
}

/// Each letter with the one before and the one after it.
fn neighbours(text: &str) -> impl Iterator<Item = (Option<char>, char, Option<char>)> + '_ {
    let before = std::iter::once(None).chain(text.chars().map(Some));
    let after = text.chars().skip(1).map(Some).chain(std::iter::once(None));
    before
        .zip(text.chars())
        .zip(after)
        .map(|((before, sign), after)| (before, sign, after))
}

/// Whether a sentence or a part of one ends before `after`.
fn ends(after: Option<char>) -> bool {
    after.is_none_or(|sign| sign.is_whitespace() || ")?!»…".contains(sign))
}

/// Whether `mark` is one that asks for a space before it. The marks of
/// `14:30`, `https://`, `%1`, `%H` and `%name%` do not.
fn asks(before: Option<char>, mark: char, after: Option<char>) -> bool {
    match mark {
        ':' | ';' | '?' | '!' => ends(after),
        '%' => {
            !before.is_some_and(|sign| sign.is_ascii_alphabetic())
                && !after.is_some_and(|sign| sign.is_ascii_alphanumeric() || sign == '%')
        }
        _ => mark == '»',
    }
}

fn space(french: &str, tell: &mut Tell) {
    for (before, mark, after) in neighbours(french) {
        if asks(before, mark, after) && !may_precede(before.map_or(0, u32::from)) {
            tell("space", format!("U+00A0 belongs before {mark}"));
        }
        if mark == '«' && after != Some(NO_BREAK) {
            tell("space", "U+00A0 belongs after «".into());
        }
    }
}

fn signs(french: &str, tell: &mut Tell) {
    for (sign, rule, right) in [
        ("'", "apostrophe", "’"),
        ("\"", "quotes", "« »"),
        ("...", "dots", "…"),
    ] {
        if french.contains(sign) {
            tell(rule, format!("{right} belongs here, not {sign}"));
        }
    }
}

fn unit(french: &str, tell: &mut Tell) {
    for word in french.split(|sign: char| !sign.is_alphanumeric()) {
        let name = word.trim_start_matches(|sign: char| sign.is_ascii_digit());
        if ["KB", "kB", "MB", "GB", "TB"].contains(&name) {
            tell("unit", format!("{name} is {}o in French", &name[..1]));
        }
    }
}

/// The blanks at the start and at the end.
fn ends_of(text: &str) -> (&str, &str) {
    let inner = text.trim_matches(' ');
    let start = text.len() - text.trim_start_matches(' ').len();
    (
        &text[..start],
        &text[(start + inner.len()).min(text.len())..],
    )
}

fn blank(entry: &Entry, tell: &mut Tell) {
    if ends_of(&entry.english) != ends_of(&entry.french) {
        tell(
            "blank",
            "The blanks at the ends differ from the English".into(),
        );
    }
    if entry.french.trim().contains("  ") && !entry.english.trim().contains("  ") {
        tell("blank", "There are two blanks in a row".into());
    }
}

/// Every place that the computer fills in, in the order of the alphabet.
/// `{*}` is a `{}` whose value is looked up again, so both count as one.
fn places(text: &str) -> Vec<&str> {
    let mut found: Vec<&str> = Vec::new();
    for (index, sign) in text.char_indices() {
        let rest = &text[index..];
        if sign == '%' && rest[1..].starts_with(|next: char| next.is_ascii_digit()) {
            found.push(&rest[..2]);
        }
        if rest.starts_with("{}") || rest.starts_with("{*}") {
            found.push("{}");
        }
    }
    found.sort_unstable();
    found
}

fn placeholder(entry: &Entry, tell: &mut Tell) {
    let (english, french) = (places(&entry.english), places(&entry.french));
    if english != french {
        tell(
            "placeholder",
            format!("The English has {english:?}, the French {french:?}"),
        );
    }
}
