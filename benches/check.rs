// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! How long each public step takes on a file as long as the one of the shell.
//! `make bench` prints the middle of nine rounds.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_i18n::{catalog, check, cities, cli, exceptions, terms::Words, Finding};
use std::hint::black_box;
use std::time::Instant;

const TEXTS: usize = 4000;

fn time<T>(name: &str, mut step: impl FnMut() -> T) {
    let mut rounds: Vec<_> = (0..9)
        .map(|_| {
            let start = Instant::now();
            black_box(step());
            start.elapsed()
        })
        .collect();
    rounds.sort_unstable();
    println!("{name:<34} {:>10.1} µs", rounds[4].as_secs_f64() * 1e6);
}

/// As many texts as the shell has, in both kinds of files.
fn files() -> (String, String) {
    let line = |n| format!("Text {n}: {{}} left? = Texte {n}\u{a0}: {{}} reste ?\n");
    let member = |n| format!("\"Text {n}\": {{\"Text {n}\": \"Texte {n}\"}}");
    let members: Vec<String> = (0..TEXTS).map(member).collect();
    (
        (0..TEXTS).map(line).collect(),
        format!("{{\n{}\n}}", members.join(",\n")),
    )
}

fn call(words: &[&str], text: &str) -> cli::Answer {
    let words: Vec<String> = words.iter().map(ToString::to_string).collect();
    cli::run(&words, &|_| Ok(text.to_owned()))
}

fn main() {
    let (lines, json) = files();
    let entries = catalog::read("fr.txt", &lines).expect("the lines are right");
    let found: Vec<Finding> = check(&entries);
    println!("{TEXTS} texts, the middle of 9 rounds");
    time("read English = French", || catalog::read("fr.txt", &lines));
    time("read JSON", || catalog::read("fr.json", &json));
    time("read the word list", Words::french);
    time("check", || check(&entries));
    time("apply an exception", || {
        exceptions::apply("space: Text 1: {} left?", &mut found.clone())
    });
    time("name a city", || cities::french("Europe/London"));
    time("command: check", || call(&["check", "fr.txt"], &lines));
    time("command: compare", || {
        call(&["compare", "fr.txt", "fr.txt"], &lines)
    });
}
