# Changelog

## [0.3.0] - 2026-12-10

### Added

- `-3`/`--three` shows the previous, current, and next month side by
  side, across the end of a year (`calr -3 1 2020` starts with December
  2019), as in `cal -3`.
- `-A`/`--after` and `-B`/`--before` show any number of months after
  and before the month, as in macOS `cal`, with the same layout: a
  range that starts in January, April, July, or October and fills a row
  has the year above each year's rows.
- `-w`/`--week-numbers` shows the ISO 8601 week number before each
  week. ISO weeks start on Monday, so `-w` also starts weeks on Monday.

### Fixed

- In the year view, a year of fewer than 4 digits is now centred as in
  `cal` (`calr 10` put it 1 column too far right).

### Changed

- The `itertools` dependency is no longer used.

## [0.2.0] - 2026-12-09

### Added

- `-M`/`--monday` starts weeks on Monday instead of Sunday, for a month
  or a whole year. Sunday is still the default.

## [0.1.1] - 2026-12-09

### Added

- As in `cal`, the month can be given before the year: `calr 4 2020`
  and `calr april 2020` show April 2020. A single value is still the
  year, and `-m` still works.

## [0.1.0] - 2026-12-09

Initial release, from chapter 13 of _Command-Line Rust_, with these
changes:

- Today is highlighted only when the output is a terminal, as in `cal`,
  and `NO_COLOR` turns it off. Before, piped or saved output contained
  escape codes.
- The unmaintained `ansi_term` crate (RUSTSEC-2021-0139) is no longer
  used.
- Prebuilt binaries for Linux, macOS (Intel and Apple Silicon), and
  Windows are attached to each GitHub release.
