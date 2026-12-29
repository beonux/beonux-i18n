// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Reads the two kinds of files that hold translations.

use crate::json;

/// One text and its translation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// The line in the file, from 1.
    pub line: usize,
    /// The English text.
    pub english: String,
    /// The French text; empty when there is none.
    pub french: String,
    /// What the text means there, when the file says so.
    pub context: Option<String>,
}

/// Reads `text`, the content of the file called `name`.
///
/// A name that ends in `.json` holds `{"context": {"English": "French"}}`,
/// where a context equal to the English says nothing, or
/// `{"English": "French"}`. Any other file holds `English = French`, one text
/// on each line, and lines that begin with `#` are remarks.
///
/// # Errors
///
/// Says in one sentence where the file cannot be read.
pub fn read(name: &str, text: &str) -> Result<Vec<Entry>, String> {
    if name.ends_with(".json") {
        json::read(text)
    } else {
        lines(text)
    }
}

fn lines(text: &str) -> Result<Vec<Entry>, String> {
    let mut entries = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let line_number = index + 1;
        let (english, french) = split(line)
            .ok_or_else(|| format!("Line {line_number} has no \" = \" between two texts."))?;
        entries.push(Entry {
            line: line_number,
            english: english.into(),
            french: french.into(),
            context: None,
        });
    }
    Ok(entries)
}

/// The two sides of the first ` = `; the second may be empty.
pub(crate) fn split(line: &str) -> Option<(&str, &str)> {
    line.split_once(" = ")
        .or_else(|| Some((line.strip_suffix(" =")?, "")))
}
