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
  -m <MONTH>             Month name or number (1-12)
  -y, --year             Show the whole current year
  -3, --three            Show the previous, current, and next month
  -A, --after <MONTHS>   Also show this many months after
  -B, --before <MONTHS>  Also show this many months before
  -M, --monday           Start weeks on Monday instead of Sunday
  -w, --week-numbers     Show ISO 8601 week numbers; weeks start on Monday
  -h, --help             Print help
  -V, --version          Print version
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

`-3` shows the month before and the month after too, across the end of a year:

```
$ calr -3 1 2020
   December 2019          January 2020         February 2020      
Su Mo Tu We Th Fr Sa  Su Mo Tu We Th Fr Sa  Su Mo Tu We Th Fr Sa  
 1  2  3  4  5  6  7            1  2  3  4                     1  
 8  9 10 11 12 13 14   5  6  7  8  9 10 11   2  3  4  5  6  7  8  
15 16 17 18 19 20 21  12 13 14 15 16 17 18   9 10 11 12 13 14 15  
22 23 24 25 26 27 28  19 20 21 22 23 24 25  16 17 18 19 20 21 22  
29 30 31              26 27 28 29 30 31     23 24 25 26 27 28 29  
                                                                  
```

`-A` and `-B` show any number of months after and before.
As in `cal`, a range that starts in January, April, July, or October and fills a row has the year above each year's rows instead of in each month's title.
With a year alone, `-A` counts from January (`calr -A 2 2020` is January to March), and `-B` adds months before the whole year.
`-y` cannot be used with `-3`, `-A`, or `-B`, nor `-3` with `-A` or `-B`.

`-w` numbers the weeks as in ISO 8601, so it also starts weeks on Monday.
The first week of a year is the one with its first Thursday; the days before it are in the last week of the year before:

```
$ calr -w 1 2021
       January 2021      
   Mo Tu We Th Fr Sa Su  
53              1  2  3  
 1  4  5  6  7  8  9 10  
 2 11 12 13 14 15 16 17  
 3 18 19 20 21 22 23 24  
 4 25 26 27 28 29 30 31  
                         
```

## Differences from `cal`

* `calr` uses the Gregorian calendar for all years. `cal` switches to the Julian calendar before September 1752, when Britain and its colonies changed calendars, so earlier dates differ.
* Months before the year 1 or after 9999 cannot be shown (`calr -3 1 1`); `cal` shows them at the edges.
* `-w` puts week numbers to the left of each week, as the Linux (util-linux) `cal -w` does; macOS `cal` has no `-w`.
* `-M` starts weeks on Monday. macOS `cal` has no such option; the Linux (util-linux) `cal` calls it `-m`, which in `calr` (and BSD `cal`) is the month.

## Author

Ken Youens-Clark <kyclark@gmail.com>
