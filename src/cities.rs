// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! French names of the cities that stand for time zones.
//!
//! The names come from the Unicode CLDR; see `LICENSES/Unicode-3.0.txt`.

/// Every city whose French name is not the English one, `zones/fr.txt`.
pub const FRENCH: &str = include_str!("../zones/fr.txt");

/// The French name of the city of `zone`, such as `Europe/London`. None means
/// that French writes it as the zone does, or that there is no such zone.
///
/// ```
/// assert_eq!(beonux_i18n::cities::french("Europe/London"), Some("Londres"));
/// assert_eq!(beonux_i18n::cities::french("Asia/Tokyo"), None);
/// ```
pub fn french(zone: &str) -> Option<&'static str> {
    FRENCH
        .lines()
        .find_map(|line| line.strip_prefix(zone)?.strip_prefix(" = "))
}
