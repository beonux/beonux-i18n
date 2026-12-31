# beonux-i18n · choosing where to start

| Project | Start here for | What you get | What you need |
| :--- | :---: | :---: | :---: |
| beonux-i18n | Checking the French of Beonux | Its words and its rules | Rust |
| pofilter | Checking PO files in many languages | General tests | Python |
| LanguageTool | Checking grammar and spelling | Sentences read as language | Java |

[pofilter](https://docs.translatehouse.org/projects/translate-toolkit/en/latest/commands/pofilter.html) is part of the Translate Toolkit. [LanguageTool](https://languagetool.org/) reads sentences, which this check does not.

Beonux keeps its texts as `English = French` or as JSON, not as PO files, and needs its own words. Neither project was measured against this one.

## Coming from pofilter or LanguageTool

- **Your texts are PO files:** stay with pofilter. There is no converter here.
- **Your texts are `English = French` or JSON:** put `beonux-i18n check FILE` where the other check stands in your CI. It ends with 0 or 1 in the same way.
- **A finding is right for others and wrong for you:** write the rule and the English text into a file and give it with `--except`. An entry that nothing needs any more fails the check, unlike a list of rules that are switched off.
- **LanguageTool finds mistakes in sentences** that this check does not see. Both can run beside each other.

## Coming from chrono-tz or ICU, for the names of cities

[chrono-tz](https://crates.io/crates/chrono-tz) knows when it is what time where, and no French names. [ICU](https://icu.unicode.org/) has the names of the cities in every language, from the same Unicode data as this list.

1. Keep chrono-tz for the time. Only the name comes from here.
2. Ask with the name of the zone: `beonux_i18n::cities::french("Europe/London")` gives `Some("Londres")`. In a terminal it is `beonux-i18n city Europe/London`.
3. `None` means that the French name is the last part of the zone, such as Paris. Write `_` as a space yourself.
4. For another language than French, stay with ICU.
