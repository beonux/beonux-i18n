// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The program. Everything it does is in `beonux_i18n::cli`.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use beonux_i18n::cli;
use std::process::ExitCode;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let load = |file: &str| std::fs::read_to_string(file).map_err(|why| format!("{file}: {why}"));
    let answer = cli::run(&arguments, &load);
    if answer.code == 2 {
        eprint!("{}", answer.text);
    } else {
        print!("{}", answer.text);
    }
    ExitCode::from(answer.code)
}
