// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! No file, right or wrong, makes the reader or a rule stop the program.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![no_main]

use beonux_i18n::{catalog, check, exceptions, terms::Words};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|text: &str| {
    for name in ["fr.txt", "fr.json"] {
        if let Ok(entries) = catalog::read(name, text) {
            let mut found = check(&entries);
            assert!(found
                .iter()
                .all(|one| entries.iter().any(|entry| entry.line == one.line)));
            exceptions::apply(text, &mut found);
        }
    }
    let _ = Words::read(text).pairs().count();
});
