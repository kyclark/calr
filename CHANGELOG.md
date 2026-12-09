# Changelog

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
