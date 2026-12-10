# calr

Rust version of `cal`, from chapter 13 of _Command-Line Rust_
(https://github.com/kyclark/command-line-rust). The logic is in
`src/lib.rs`; `src/main.rs` only parses the arguments and calls `run()`.
Only `Args` and `run` are public: the crate also publishes a library,
and anything `pub` becomes API others can depend on.

## Behavior

- Output matches the macOS (BSD) `cal`, including the trailing spaces
  on each line: every month is 8 lines of 22 columns (25 with `-w`).
- Today is highlighted (reverse video) only when stdout is a terminal
  and `NO_COLOR` is unset, as `Style`'s `highlight` field.
  Piped output must never contain escape codes.
- Positional values follow `cal`: one is the year, two are the month
  and the year. clap fills positionals from the left, so `resolve()`
  sorts them out and checks the year with clap's own parser, keeping
  clap's error messages and exit status 2.
- Every view is a list of months laid out three to a row by
  `format_months()`: one month, `-3`/`-A`/`-B`, and the whole year
  alike. As in macOS `cal`, a range that starts in January, April,
  July, or October and has at least 3 months gets a year line above
  each year's rows and month names without the year. A year alone
  starts in January and shows 11 more months unless `-A` says.
  `month_range()` refuses months outside years 1-9999.
- `-w` (ISO week numbers) turns on Monday-first weeks in `resolve()`,
  so each row is one ISO week; it adds a 3-column margin to each month.
  macOS `cal` has no `-w`, so its expected files come from calr
  (checked by hand) and the unit tests check every number against
  chrono.
- Known difference from `cal`, documented in the README and chosen by
  the user: all years use the Gregorian calendar (`cal` uses the Julian
  calendar before September 1752).

## Development

- `cargo test` runs the unit tests in `src/lib.rs` and the CLI tests in
  `tests/cli.rs`, which compare output with the files in
  `tests/expected/`.
- The expected outputs come from the system `cal`: `./mk-outs.sh`
  regenerates them. Run it on macOS; the util-linux `cal` on Linux
  formats differently.
- `.gitattributes` keeps `tests/expected` byte for byte; without it, git
  on Windows converts it to `\r\n` and the tests fail.
- CI (`.github/workflows/ci.yml`) runs `cargo fmt --check`, then tests,
  clippy (`-D warnings`), and `cargo install --locked` on Linux, macOS,
  and Windows. Run `cargo fmt` (80 columns, `rustfmt.toml`) and
  `cargo clippy --all-targets -- -D warnings` before committing.
- `Cargo.lock` is committed; use `--locked` so it is what gets tested.
- The README's examples are real output; rerun them after changing
  output.

## Releases

Read `RELEASING.md` before changing the version, tags, or
`.github/workflows/`. Pushing a `vX.Y.Z` tag runs `release.yml`, which
publishes to crates.io and creates the GitHub release with binaries;
commits to `main` publish nothing. A release needs a matching
`CHANGELOG.md` entry, or the workflow stops. Do not push tags or run
`cargo publish` without the user's explicit go-ahead: crates.io never
allows a version to be re-uploaded.
