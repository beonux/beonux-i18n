// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Reads the part of JSON that a file of translations uses: objects and
//! strings, at most one object inside the other.

use crate::catalog::Entry;

struct Reader<'a> {
    rest: std::str::Chars<'a>,
    line: usize,
}

type Read<T> = Result<T, String>;

/// Every translation in `text`.
pub(crate) fn read(text: &str) -> Read<Vec<Entry>> {
    let mut reader = Reader {
        rest: text.chars(),
        line: 1,
    };
    let mut entries = Vec::new();
    reader.object(&mut |reader, key, line| reader.french(key, line, &mut entries))?;
    match reader.next_sign() {
        None => Ok(entries),
        Some(_) => Err(reader.wrong("the end of the file")),
    }
}

impl Reader<'_> {
    fn wrong(&self, wanted: &str) -> String {
        format!("Line {} should have {wanted} here.", self.line)
    }

    fn next(&mut self) -> Option<char> {
        let sign = self.rest.next();
        self.line += usize::from(sign == Some('\n'));
        sign
    }

    /// The next letter that is not a space.
    fn next_sign(&mut self) -> Option<char> {
        while let Some(sign) = self.next() {
            if !sign.is_ascii_whitespace() {
                return Some(sign);
            }
        }
        None
    }

    /// An object; `each` reads the value of each of its keys.
    fn object(&mut self, each: &mut dyn FnMut(&mut Self, String, usize) -> Read<()>) -> Read<()> {
        if self.next_sign() != Some('{') {
            return Err(self.wrong("an opening brace"));
        }
        self.members(each)
    }

    /// What follows an opening brace, up to its closing one.
    fn members(&mut self, each: &mut dyn FnMut(&mut Self, String, usize) -> Read<()>) -> Read<()> {
        let mut sign = self.next_sign();
        if sign == Some('}') {
            return Ok(());
        }
        loop {
            if sign != Some('"') {
                return Err(self.wrong("a text in quotation marks"));
            }
            let line = self.line;
            let key = self.string()?;
            if self.next_sign() != Some(':') {
                return Err(self.wrong("a colon"));
            }
            each(self, key, line)?;
            match self.next_sign() {
                Some(',') => sign = self.next_sign(),
                Some('}') => return Ok(()),
                _ => return Err(self.wrong("a comma or a closing brace")),
            }
        }
    }

    /// The French of the English `key`, or all texts of the context `key`.
    fn french(&mut self, key: String, line: usize, entries: &mut Vec<Entry>) -> Read<()> {
        match self.next_sign() {
            Some('"') => {
                let french = self.string()?;
                entries.push(Entry {
                    line,
                    english: key,
                    french,
                    context: None,
                });
                Ok(())
            }
            Some('{') => self.members(&mut |reader, english, line| {
                if reader.next_sign() != Some('"') {
                    return Err(reader.wrong("a text in quotation marks"));
                }
                let french = reader.string()?;
                let context = (key != english).then(|| key.clone());
                entries.push(Entry {
                    line,
                    english,
                    french,
                    context,
                });
                Ok(())
            }),
            _ => Err(self.wrong("a text or an object")),
        }
    }

    /// The rest of a string whose opening mark is read.
    fn string(&mut self) -> Read<String> {
        let mut text = String::new();
        loop {
            match self.next() {
                Some('"') => return Ok(text),
                Some('\\') => text.push(self.escaped()?),
                Some(sign) if sign >= ' ' => text.push(sign),
                _ => return Err(self.wrong("the end of a text")),
            }
        }
    }

    fn escaped(&mut self) -> Read<char> {
        const SHORT: [(char, char); 8] = [
            ('"', '"'),
            ('\\', '\\'),
            ('/', '/'),
            ('n', '\n'),
            ('t', '\t'),
            ('r', '\r'),
            ('b', '\u{8}'),
            ('f', '\u{c}'),
        ];
        let sign = self.next();
        if sign == Some('u') {
            return self.numbered();
        }
        SHORT
            .iter()
            .find(|(short, _)| Some(*short) == sign)
            .map(|(_, meant)| *meant)
            .ok_or_else(|| self.wrong("a letter that JSON knows after a backslash"))
    }

    /// A letter by its number, which takes two numbers beyond U+FFFF.
    fn numbered(&mut self) -> Read<char> {
        let mut number = self.four()?;
        if (0xD800..0xDC00).contains(&number) && self.next() == Some('\\') {
            self.next();
            let second = self.four()?;
            if (0xDC00..0xE000).contains(&second) {
                number = 0x10000 + ((number - 0xD800) << 10) + (second - 0xDC00);
            }
        }
        char::from_u32(number).ok_or_else(|| self.wrong("the number of a letter"))
    }

    fn four(&mut self) -> Read<u32> {
        let mut number = 0;
        for _ in 0..4 {
            let digit = self.next().and_then(|sign| sign.to_digit(16));
            number = number * 16 + digit.ok_or_else(|| self.wrong("four digits"))?;
        }
        Ok(number)
    }
}
