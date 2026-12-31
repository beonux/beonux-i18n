// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The command as a person calls it.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_i18n::cli::{run, Answer, USAGE};
use std::process::Command;

fn load(file: &str) -> Result<String, String> {
    match file {
        "good.txt" => Ok("Displays = Écrans\nNo = Non\n".into()),
        "bad.txt" => Ok("Displays = Moniteurs\nEmpty =\n".into()),
        "other.txt" => Ok("No = Pas\nEmpty =\n".into()),
        "broken.txt" => Ok("nothing".into()),
        "list" => Ok("word: Displays\n".into()),
        _ => Err(format!("{file}: not there")),
    }
}

fn call(line: &str) -> Answer {
    let words: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
    run(&words, &load)
}

fn answer(code: u8, text: &str) -> Answer {
    Answer {
        text: text.into(),
        code,
    }
}

#[test]
fn right_texts_pass() {
    assert_eq!(
        call("check good.txt"),
        answer(0, "2 texts, 0 to repair, 0 without French\n")
    );
}

#[test]
fn a_wrong_text_is_shown_with_its_place() {
    let told = "bad.txt:1: word: The word list has Écrans\n    Displays\n    Moniteurs\n\
                bad.txt:2: empty: There is no French text.\n    Empty\n    \n\
                4 texts, 1 to repair, 1 without French\n";
    assert_eq!(call("check good.txt bad.txt"), answer(1, told));
}

#[test]
fn an_exception_lets_a_text_pass() {
    let told = "bad.txt:2: empty: There is no French text.\n    Empty\n    \n\
                2 texts, 0 to repair, 1 without French\n";
    assert_eq!(call("check --except list bad.txt"), answer(0, told));
    let told = "This exception is not needed any more: word: Displays\n\
                2 texts, 1 to repair, 0 without French\n";
    assert_eq!(call("check --except list good.txt"), answer(1, told));
}

#[test]
fn two_forms_of_one_word_are_shown() {
    let told = "Displays\n    Moniteurs  (bad.txt)\n    Écrans  (good.txt)\n\
                No\n    Non  (good.txt)\n    Pas  (other.txt)\n";
    assert_eq!(
        call("compare good.txt bad.txt other.txt good.txt"),
        answer(0, told)
    );
}

#[test]
fn no_text_gives_orders_to_the_terminal() {
    // A file of translations comes from many hands. Its signs are shown, and never obeyed.
    let file = |name: &str| match name {
        "one.json" => Ok("{\"Save\\u001b[2J\": \"Sauver\\n::error::no !\"}".into()),
        "two.json" => Ok("{\"Save\\u001b[2J\": \"Garder\\u202e\"}".into()),
        "wrong\u{1b}[31m" => Err(format!("{name}: nobody can read it")),
        _ => Ok("word: Never\u{7}\n".into()),
    };
    let call = |words: &[&str]| {
        run(
            &words.iter().map(ToString::to_string).collect::<Vec<_>>(),
            &file,
        )
    };
    for (words, shown) in [
        (
            &["check", "one.json"][..],
            "\n    Save\\u{1b}[2J\n    Sauver\\n::error::no !\n",
        ),
        (
            &["check", "--except", "list\u{1b}", "two.json"],
            "any more: word: Never\\u{7}\n",
        ),
        (
            &["compare", "one.json", "two.json"],
            "    Garder\\u{202e}  (two.json)\n",
        ),
        (
            &["check", "wrong\u{1b}[31m"],
            "wrong\\u{1b}[31m: nobody can read it\n",
        ),
        (&["city", "Europe/\u{1b}[31mParis"], "\\u{1b}[31mParis\n"),
    ] {
        let text = call(words).text;
        assert!(text.contains(shown), "{text:?}");
        assert!(
            text.chars().all(|sign| sign == '\n' || !sign.is_control()),
            "{text:?}"
        );
    }
}

#[test]
fn a_city_is_named() {
    assert_eq!(call("city Europe/London"), answer(0, "Londres\n"));
    assert_eq!(call("city America/New_York"), answer(0, "New York\n"));
}

#[test]
fn help_and_version_are_told() {
    assert_eq!(call("--help"), answer(0, USAGE));
    assert_eq!(call("--version"), answer(0, "beonux-i18n 0.0.1\n"));
}

#[test]
fn a_wrong_call_shows_the_usage() {
    for line in [
        "",
        "check",
        "check --except list",
        "check --wrong",
        "compare good.txt",
        "city",
    ] {
        assert_eq!(call(line), answer(2, USAGE), "{line}");
    }
}

#[test]
fn a_file_that_cannot_be_read_is_named() {
    assert_eq!(call("check none.txt"), answer(2, "none.txt: not there\n"));
    assert_eq!(
        call("check --except none good.txt"),
        answer(2, "none: not there\n")
    );
    assert_eq!(
        call("compare good.txt none.txt"),
        answer(2, "none.txt: not there\n")
    );
    let why = "broken.txt: Line 1 has no \" = \" between two texts.\n";
    assert_eq!(call("check broken.txt"), answer(2, why));
}

/// The program itself: the right stream and the right number.
#[test]
fn the_program_answers() {
    let program = |arguments: &[&str]| {
        let done = Command::new(env!("CARGO_BIN_EXE_beonux-i18n"))
            .args(arguments)
            .output()
            .unwrap();
        (
            done.status.code(),
            !done.stdout.is_empty(),
            !done.stderr.is_empty(),
        )
    };
    assert_eq!(program(&["--version"]), (Some(0), true, false));
    assert_eq!(
        program(&["check", "terms/none.txt"]),
        (Some(2), false, true)
    );
    assert_eq!(program(&["check", "zones/fr.txt"]), (Some(0), true, false));
}
