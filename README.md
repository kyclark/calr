# calr

Rust version of `cal`

## Install

With Cargo:

```
$ cargo install calr
```

Or, without a Rust toolchain, download a prebuilt binary for Linux,
macOS, or Windows from the
[GitHub releases](https://github.com/kyclark/calr/releases).

## Usage

```
$ calr -h
Rust version of cal

Usage: calr [OPTIONS] [MONTH] [YEAR]

Arguments:
  [MONTH]  Month name or number (1-12), if a year follows
  [YEAR]   Year (1-9999); a single value is the year

Options:
  -m <MONTH>     Month name or number (1-12)
  -y, --year     Show the whole current year
  -M, --monday   Start weeks on Monday instead of Sunday
  -h, --help     Print help
  -V, --version  Print version
```

With no arguments, `calr` shows the current month, with today highlighted:

```
$ calr
```

Give a year to show the whole year, or a month and a year to show one month, as with `cal`.
A month may be a number or any unambiguous start of its name, in any case:

```
$ calr feb 2020
   February 2020      
Su Mo Tu We Th Fr Sa  
                   1  
 2  3  4  5  6  7  8  
 9 10 11 12 13 14 15  
16 17 18 19 20 21 22  
23 24 25 26 27 28 29  
                      
```

A single value is always the year, so `calr 4` shows the year 4.
The month can also be given with `-m`, which without a year uses the current year (`calr -m feb`).
`-y` shows the whole current year.
An ambiguous or unknown month is an error:

```
$ calr -m ju
Invalid month "ju"
```

Today is highlighted only when the output is a terminal, so output that is piped or saved has no escape codes.
Set `NO_COLOR` to turn the highlighting off.

Weeks start on Sunday, as in `cal`; `-M` starts them on Monday:

```
$ calr -M 2 2020
   February 2020      
Mo Tu We Th Fr Sa Su  
                1  2  
 3  4  5  6  7  8  9  
10 11 12 13 14 15 16  
17 18 19 20 21 22 23  
24 25 26 27 28 29     
                      
```

## Differences from `cal`

* `calr` uses the Gregorian calendar for all years. `cal` switches to the Julian calendar before September 1752, when Britain and its colonies changed calendars, so earlier dates differ.
* `-M` starts weeks on Monday. macOS `cal` has no such option; the Linux (util-linux) `cal` calls it `-m`, which in `calr` (and BSD `cal`) is the month.

## Author

Ken Youens-Clark <kyclark@gmail.com>
