<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Threat model (beonux-i18n)

## What is protected

Translations come from many hands, and a check in CI reads them before a person does. A file that is damaged or made to do harm must not stop the check, pass as right, or speak through the terminal of whoever runs it.

The program reads the files that it is told to read, and writes to the terminal. It writes no file, opens no network connection, starts no program and has no unsafe code. It uses no crate of others.

## Threats

| # | Threat | What stops it | Shown by |
| :--- | :--- | :--- | :--- |
| T1 | A damaged file stops the program | Each sign is read once, and a wrong one is told with its line | the fuzz target `read` |
| T2 | Objects inside objects, until the memory is gone | One object inside the other is read, and a third is a fault | `members` in [json.rs](../src/json.rs), the fuzz target `read` |
| T3 | A text gives orders to the terminal, hides a line or writes one into the log of CI | Control signs and signs that turn the direction of reading are written out | `no_text_gives_orders_to_the_terminal` in [command.rs](../tests/command.rs) |
| T4 | A wrong text passes because a file cannot be read | The program ends with 2, and with 1 when something is to repair | `a_file_that_cannot_be_read_is_named` in [command.rs](../tests/command.rs) |
| T5 | An exception hides more than it says | It takes out the text that it names, and is told when it names none | the theorem `stays_iff`, `an_exception_lets_a_text_pass` in [command.rs](../tests/command.rs) |
| T6 | A place to fill in is lost, so a program shows a wrong number or stops | Each place appears as often in French as in English | the theorem `same_places_iff` |

## What is not stopped

- **A text that is wrong and well formed.** The rules know spaces, marks and words. Whether a sentence says the same as the English is for a person to read.
- **A very large file.** It is read whole into the memory. Whoever chooses the files of a check chooses their size.
- **A changed word list.** `terms/fr.txt` says what is right, so a change of it wants the same care as a change of the code.

## Reports

A file that stops the program, or a text that reaches the terminal as an order, is worth a private report. [SECURITY.md](../SECURITY.md) says how.
