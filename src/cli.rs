// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The command `beonux-i18n`.

use crate::{catalog, check, cities, exceptions, Finding};
use catalog::Entry;
use std::collections::BTreeMap;
use std::fmt::Write;

/// How to use the command.
pub const USAGE: &str = "\
beonux-i18n check [--except FILE] FILE...   check French texts against the rules and the word list
beonux-i18n compare FILE FILE...            show English texts that have more than one French form
beonux-i18n city ZONE                       the French name of the city of a time zone
beonux-i18n --version
";

/// What the command says, and how it ends: 0 for all right, 1 for something
/// to repair, 2 for a wrong call or a file that cannot be read.
#[derive(Debug, PartialEq, Eq)]
pub struct Answer {
    /// The text for the person.
    pub text: String,
    /// The number the program ends with.
    pub code: u8,
}

/// Reads a file by its name.
pub type Load<'a> = &'a dyn Fn(&str) -> Result<String, String>;

/// Runs the command with `arguments`, without the name of the program.
pub fn run(arguments: &[String], load: Load) -> Answer {
    let words: Vec<&str> = arguments.iter().map(String::as_str).collect();
    let result = match words.as_slice() {
        ["check", rest @ ..] => check_call(rest, load),
        ["compare", files @ ..] => compare_call(files, load),
        ["city", zone] => Ok(city(zone)),
        ["--version"] => Ok(right(
            concat!("beonux-i18n ", env!("CARGO_PKG_VERSION"), "\n").into(),
        )),
        ["--help"] => Ok(right(USAGE.into())),
        _ => Err(usage()),
    };
    result.unwrap_or_else(|why| Answer {
        text: why + "\n",
        code: 2,
    })
}

fn usage() -> String {
    USAGE.trim_end().into()
}

fn check_call(words: &[&str], load: Load) -> Result<Answer, String> {
    let (list, files) = match words {
        ["--except", list, files @ ..] => (load(list)?, files),
        files => (String::new(), files),
    };
    if files.is_empty() || files[0].starts_with('-') {
        return Err(usage());
    }
    check_files(files, &list, load)
}

fn compare_call(files: &[&str], load: Load) -> Result<Answer, String> {
    if files.len() < 2 {
        return Err(usage());
    }
    compare(files, load)
}

fn right(text: String) -> Answer {
    Answer { text, code: 0 }
}

fn city(zone: &str) -> Answer {
    let own = zone.rsplit('/').next().unwrap_or(zone).replace('_', " ");
    right(cities::french(zone).map_or(own, str::to_owned) + "\n")
}

fn open(file: &str, load: Load) -> Result<Vec<Entry>, String> {
    catalog::read(file, &load(file)?).map_err(|why| format!("{file}: {why}"))
}

fn check_files(files: &[&str], list: &str, load: Load) -> Result<Answer, String> {
    let mut all = Vec::new();
    let mut texts = 0;
    let mut places = Vec::new();
    for file in files {
        let entries = open(file, load)?;
        texts += entries.len();
        for finding in check(&entries) {
            places.push((*file, finding.clone()));
            all.push(finding);
        }
    }
    let unused = exceptions::apply(list, &mut all);
    places.retain(|(_, finding)| all.contains(finding));
    Ok(report(&places, &unused, texts))
}

fn report(places: &[(&str, Finding)], unused: &[String], texts: usize) -> Answer {
    let mut text = String::new();
    for (file, finding) in places {
        let Finding {
            line,
            rule,
            english,
            french,
            why,
        } = finding;
        let _ = writeln!(
            text,
            "{file}:{line}: {rule}: {why}\n    {english}\n    {french}"
        );
    }
    for line in unused {
        let _ = writeln!(text, "This exception is not needed any more: {line}");
    }
    let notes = places
        .iter()
        .filter(|(_, finding)| finding.is_note())
        .count();
    let wrong = places.len() - notes + unused.len();
    let _ = writeln!(
        text,
        "{texts} texts, {wrong} to repair, {notes} without French"
    );
    Answer {
        text,
        code: u8::from(wrong > 0),
    }
}

/// The French forms of each English text, with the files that have them.
type Forms<'a> = BTreeMap<String, BTreeMap<String, Vec<&'a str>>>;

/// A text with French and without a context that gives it another meaning.
fn plain(entry: &Entry) -> bool {
    !entry.french.is_empty() && entry.context.is_none()
}

fn compare(files: &[&str], load: Load) -> Result<Answer, String> {
    let mut forms = Forms::new();
    for file in files {
        for entry in open(file, load)?.into_iter().filter(plain) {
            let seen = forms
                .entry(entry.english)
                .or_default()
                .entry(entry.french)
                .or_default();
            if !seen.contains(file) {
                seen.push(file);
            }
        }
    }
    let mut text = String::new();
    for (english, french) in forms.iter().filter(|(_, french)| french.len() > 1) {
        let _ = writeln!(text, "{english}");
        for (form, seen) in french {
            let _ = writeln!(text, "    {form}  ({})", seen.join(", "));
        }
    }
    Ok(right(text))
}
