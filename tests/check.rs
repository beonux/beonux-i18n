// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! What the rules and the word list find, one text at a time.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_i18n::catalog::{self, Entry};
use beonux_i18n::terms::{self, Words};
use beonux_i18n::{check, cities, exceptions};

/// The rules that one text breaks, in order.
fn rules(english: &str, french: &str) -> Vec<&'static str> {
    let entry = Entry {
        line: 1,
        english: english.into(),
        french: french.into(),
        context: None,
    };
    check(&[entry])
        .into_iter()
        .map(|finding| finding.rule)
        .collect()
}

/// The rules that French alone breaks.
fn french(text: &str) -> Vec<&'static str> {
    rules(text, text)
}

#[test]
fn a_mark_needs_the_space_that_does_not_break() {
    for right in [
        "Prêt\u{a0}?",
        "Prêt\u{a0}?!",
        "Note\u{a0}: oui",
        "50\u{a0}%",
        "(?)",
        "?",
        "Oui\u{a0}; non",
    ] {
        assert_eq!(french(right), [""; 0], "{right}");
    }
    for wrong in [
        "Prêt ?",
        "Prêt?",
        "Prêt\u{202f}?",
        "Note : oui",
        "50 %",
        "50%",
        "Oui ; non",
        "Non !",
    ] {
        assert_eq!(french(wrong), ["space"], "{wrong}");
    }
}

#[test]
fn quotation_marks_hold_their_spaces() {
    assert_eq!(french("«\u{a0}Oui\u{a0}»"), [""; 0]);
    assert_eq!(french("« Oui »"), ["space", "space"]);
    assert_eq!(french("«"), ["space"]);
}

#[test]
fn marks_that_are_not_punctuation_are_left_alone() {
    for right in [
        "14:30",
        "https://beonux.com",
        "%H:%M",
        "%1 %2",
        "a?b",
        "100%%1",
        "%command% ici",
    ] {
        assert_eq!(french(right), [""; 0], "{right}");
    }
    assert_eq!(french("%1%"), ["space"]);
}

#[test]
fn french_has_its_own_signs() {
    assert_eq!(french("l'app"), ["apostrophe"]);
    assert_eq!(french("\"Oui\""), ["quotes"]);
    assert_eq!(french("Attendez..."), ["dots"]);
    assert_eq!(french("L’app…"), [""; 0]);
}

#[test]
fn sizes_are_counted_in_octets() {
    for wrong in ["30 GB", "30GB", "5 kB", "5 KB", "2 MB", "1 TB"] {
        assert_eq!(french(wrong), ["unit"], "{wrong}");
    }
    assert_eq!(french("30 Go, GBA"), [""; 0]);
}

#[test]
fn blanks_are_those_of_the_english() {
    assert_eq!(rules(" left", " restant"), [""; 0]);
    assert_eq!(rules(" left", "restant"), ["blank"]);
    assert_eq!(rules("left", "restant "), ["blank"]);
    assert_eq!(rules("a b", "a  b"), ["blank"]);
    assert_eq!(rules("{}  {}", "{}  {}"), [""; 0]);
    assert_eq!(rules(" ", " "), [""; 0]);
}

#[test]
fn every_place_is_filled_in_as_often() {
    assert_eq!(rules("%1 of %2", "%2, dont %1"), [""; 0]);
    assert_eq!(rules("Remove {}", "Retirer {*}"), [""; 0]);
    assert_eq!(rules("%1 of %2", "%1 de %1"), ["placeholder"]);
    assert_eq!(rules("Remove {}", "Retirer"), ["placeholder"]);
}

#[test]
fn a_word_of_the_list_has_its_french() {
    assert_eq!(rules("Displays", "Écrans"), [""; 0]);
    assert_eq!(rules("Displays", "Affichages"), ["word"]);
    assert_eq!(rules("Lock screen", "Verrouillage"), ["word"]);
    assert_eq!(rules("All displays", "Tous les moniteurs"), [""; 0]);
}

#[test]
fn some_words_hold_inside_a_sentence() {
    assert_eq!(
        rules("Open System Settings", "Ouvrir les paramètres système"),
        [""; 0]
    );
    assert_eq!(
        rules("Open System Settings", "Ouvrir les réglages"),
        ["word"]
    );
    assert_eq!(rules("On the lock screen", "Au verrouillage"), ["word"]);
    assert_eq!(
        rules("Change system settings", "Modifier des réglages"),
        [""; 0]
    );
    assert_eq!(rules("Block screens", "Bloquer"), [""; 0]);
}

#[test]
fn names_stay_as_they_are() {
    assert_eq!(rules("Join Wi-Fi", "Rejoindre le Wi-Fi"), [""; 0]);
    assert_eq!(rules("Join Wi-Fi", "Rejoindre le réseau"), ["name"]);
    assert_eq!(rules("Docking", "Ancrage"), [""; 0]);
}

#[test]
fn a_context_gives_a_word_another_meaning() {
    let entries = catalog::read("fr.json", include_str!("data/shell.json")).unwrap();
    let found: Vec<_> = check(&entries)
        .into_iter()
        .map(|one| (one.line, one.rule))
        .collect();
    assert_eq!(found, [(3, "word"), (7, "empty")]);
    assert_eq!(entries[1].context.as_deref(), Some("computer chassis type"));
    assert_eq!(
        entries[3],
        Entry {
            line: 9,
            english: "%1 left".into(),
            french: "reste %1".into(),
            context: None
        }
    );
}

#[test]
fn a_file_of_lines_is_read() {
    let entries = catalog::read("fr.txt", "# Remark\n\nA = B = C\nD =\n").unwrap();
    let texts: Vec<_> = entries
        .iter()
        .map(|e| (e.line, &*e.english, &*e.french))
        .collect();
    assert_eq!(texts, [(3, "A", "B = C"), (4, "D", "")]);
    assert_eq!(
        catalog::read("fr.txt", "A = B\nC").unwrap_err(),
        "Line 2 has no \" = \" between two texts."
    );
}

#[test]
fn every_escape_of_json_is_read() {
    let entries = catalog::read("a.json", r#"{"a":"\"\\\/\n\t\r\b\f\u00e9\ud83d\ude00"}"#).unwrap();
    assert_eq!(entries[0].french, "\"\\/\n\t\r\u{8}\u{c}é😀");
    assert_eq!(catalog::read("a.json", "{ }").unwrap(), []);
}

#[test]
fn a_broken_file_says_where() {
    for (text, wanted) in [
        ("", "an opening brace"),
        ("{", "a text in quotation marks"),
        ("{\"a\"", "a colon"),
        ("{\"a\":1", "a text or an object"),
        ("{\"a\":\"b\"", "a comma or a closing brace"),
        ("{\"a\":{\"b\":1", "a text in quotation marks"),
        ("{\"a\":{\"b\":\"", "the end of a text"),
        ("{\"a\":\"b", "the end of a text"),
        ("{\"a", "the end of a text"),
        ("{\"a\":\"\\x", "a letter that JSON knows after a backslash"),
        ("{\"a\":\"\\u00g", "four digits"),
        ("{\"a\":\"\\ud800x", "the number of a letter"),
        ("{\"a\":\"\\ud800\\u00", "four digits"),
        ("{\"a\":\"\\udc00", "the number of a letter"),
        ("{\"a\":\"\\ud800\\u0041", "the number of a letter"),
        ("{} x", "the end of the file"),
    ] {
        let why = catalog::read("a.json", text).unwrap_err();
        assert_eq!(why, format!("Line 1 should have {wanted} here."), "{text}");
    }
    assert_eq!(
        catalog::read("a.json", "{\n\n1").unwrap_err(),
        "Line 3 should have a text in quotation marks here."
    );
}

#[test]
fn an_exception_is_used_or_fails() {
    let entry = |english: &str| Entry {
        line: 1,
        english: english.into(),
        french: "Non !".into(),
        context: None,
    };
    let mut found = check(&[entry("No!"), entry("Never!")]);
    let unused = exceptions::apply("# Why\n\nspace: No!\nspace: Yes!\nnonsense\n", &mut found);
    assert_eq!(unused, ["space: Yes!", "nonsense"]);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].english, "Never!");
}

#[test]
fn a_city_has_its_french_name() {
    assert_eq!(cities::french("Europe/London"), Some("Londres"));
    assert_eq!(cities::french("Europe/Lon"), None);
    assert_eq!(cities::french("Asia/Tokyo"), None);
}

/// The files of this repository keep to their own rules.
#[test]
fn the_own_lists_are_right() {
    let words = Words::french();
    let mut seen = std::collections::BTreeSet::new();
    for (english, forms) in words.pairs() {
        assert!(seen.insert(english), "{english} stands twice");
        for form in forms {
            assert_eq!(rules(english, form), [""; 0], "{english}");
        }
    }
    assert!(words.kept().contains(&"Beonux"));
    let parted = terms::FRENCH
        .lines()
        .filter(|line| line.starts_with('['))
        .count();
    assert_eq!(parted, 3);
    let zones = catalog::read("zones", cities::FRENCH).unwrap();
    assert!(zones.windows(2).all(|two| two[0].english < two[1].english));
    for zone in &zones {
        assert_eq!(french(&zone.french), [""; 0]);
        assert_eq!(cities::french(&zone.english), Some(&*zone.french));
    }
}

#[test]
fn a_word_list_leaves_out_a_line_without_two_sides() {
    assert_eq!(
        Words::read("[whole]\nnothing\nA = B | C\n")
            .pairs()
            .collect::<Vec<_>>(),
        [("A", &["B", "C"][..])]
    );
}
