// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Texts that break a rule for a good reason.
//!
//! Each line is `rule: English text`. An exception that nothing needs any
//! more fails the check, so that the list stays short.

use crate::Finding;

/// Takes out of `found` what `list` allows. Answers the lines of the list
/// that allowed nothing.
pub fn apply(list: &str, found: &mut Vec<Finding>) -> Vec<String> {
    let mut unused = Vec::new();
    for line in list
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
    {
        let before = found.len();
        if let Some((rule, english)) = line.split_once(": ") {
            found.retain(|finding| finding.rule != rule || finding.english != english);
        }
        if found.len() == before {
            unused.push(line.to_owned());
        }
    }
    unused
}
