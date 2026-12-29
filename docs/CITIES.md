# Where the city names come from

[zones/fr.txt](../zones/fr.txt) holds French names of cities for time zones. They come from the [Unicode CLDR](https://github.com/unicode-org/cldr-json), version 49.0.0, file `cldr-json/cldr-dates-full/main/fr/timeZoneNames.json`, entry `exemplarCity` of each zone.

These changes were made:

- A name that equals the last part of the zone is left out.
- `'` is written `’`.
- The CLDR keeps some old names of zones. Thirteen of them have the name that the time zone database uses today, such as `Asia/Kolkata` for `Asia/Calcutta`.
- `Etc/Unknown` is left out.

The names themselves are those of the CLDR. The [Unicode License v3](../LICENSES/Unicode-3.0.txt) asks to keep its notice with every copy, and so does a program that contains the file.
