use anyhow::{bail, Result};
use chrono::{Datelike, Local, NaiveDate};
use clap::{
    builder::TypedValueParser, error::ErrorKind, CommandFactory, Parser,
};
use itertools::izip;
use std::{
    env,
    ffi::OsStr,
    io::{self, IsTerminal},
    process::ExitCode,
};

#[derive(Debug, Parser)]
#[command(author, version, about)]
/// Rust version of `cal`
pub struct Args {
    /// Month name or number (1-12), if a year follows
    #[arg(value_name = "MONTH")]
    first: Option<String>,

    /// Year (1-9999); a single value is the year
    #[arg(value_name = "YEAR")]
    second: Option<String>,

    /// Month name or number (1-12)
    #[arg(short)]
    month: Option<String>,

    /// Show the whole current year
    #[arg(short('y'), long("year"), conflicts_with("month"))]
    show_current_year: bool,

    /// Start weeks on Monday instead of Sunday
    #[arg(short = 'M', long)]
    monday: bool,
}

/// The month and year to show, from the arguments
#[derive(Debug, PartialEq)]
struct Request {
    /// Not yet checked, so that a bad month is reported like one from -m
    month: Option<String>,
    year: Option<i32>,
    show_current_year: bool,
    monday: bool,
}

// --------------------------------------------------
/// Sorts out the positional arguments, as cal does: one value is the
/// year, and two are the month and the year. clap fills positional
/// arguments from the left, so it puts a lone year in `first`; the year is
/// therefore checked here, with clap's own parser and error messages.
fn resolve(args: Args) -> Result<Request, clap::Error> {
    let cmd = Args::command();
    let (month, year) = match (args.first, args.second) {
        (Some(month), Some(year)) => (Some(month), Some(year)),
        (Some(year), None) => (None, Some(year)),
        _ => (None, None),
    };

    if args.show_current_year && year.is_some() {
        return Err(cmd.clone().error(
            ErrorKind::ArgumentConflict,
            "the argument '--year' cannot be used with '[YEAR]'",
        ));
    }
    if args.month.is_some() && month.is_some() {
        return Err(cmd.clone().error(
            ErrorKind::ArgumentConflict,
            "the argument '-m <MONTH>' cannot be used with '[MONTH]'",
        ));
    }

    let year_arg = cmd
        .get_arguments()
        .find(|arg| arg.get_id() == "second")
        .expect("YEAR argument");
    let year = year
        .map(|year| {
            clap::value_parser!(i32).range(1..=9999).parse_ref(
                &cmd,
                Some(year_arg),
                OsStr::new(&year),
            )
        })
        .transpose()?;

    Ok(Request {
        month: args.month.or(month),
        year,
        show_current_year: args.show_current_year,
        monday: args.monday,
    })
}

const LINE_WIDTH: usize = 22;
const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

// --------------------------------------------------
/// Runs calr, printing any error, and returns the exit code
pub fn run(args: Args) -> ExitCode {
    let request = match resolve(args) {
        Ok(request) => request,
        Err(e) => {
            // Printed and coded like clap's own errors (exit status 2)
            let _ = e.print();
            return ExitCode::from(e.exit_code() as u8);
        }
    };

    match print_calendar(request) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

// --------------------------------------------------
fn print_calendar(args: Request) -> Result<()> {
    let today = Local::now().date_naive();
    let mut month = args.month.map(parse_month).transpose()?;
    let mut year = args.year;

    if args.show_current_year {
        month = None;
        year = Some(today.year());
    } else if month.is_none() && year.is_none() {
        month = Some(today.month());
        year = Some(today.year());
    }
    let year = year.unwrap_or(today.year());

    // Like cal, highlight today only on a terminal, so piped or saved
    // output has no escape codes. NO_COLOR (https://no-color.org) turns
    // it off.
    let highlight = (io::stdout().is_terminal()
        && env::var_os("NO_COLOR").is_none_or(|v| v.is_empty()))
    .then_some(today);

    match month {
        Some(month) => {
            let lines = format_month(year, month, true, highlight, args.monday);
            println!("{}", lines.join("\n"));
        }
        None => {
            println!("{year:>32}");
            let months: Vec<_> = (1..=12)
                .map(|month| {
                    format_month(year, month, false, highlight, args.monday)
                })
                .collect();

            for (i, chunk) in months.chunks(3).enumerate() {
                if let [m1, m2, m3] = chunk {
                    for lines in izip!(m1, m2, m3) {
                        println!("{}{}{}", lines.0, lines.1, lines.2);
                    }
                    if i < 3 {
                        println!();
                    }
                }
            }
        }
    }

    Ok(())
}

// --------------------------------------------------
fn parse_month(month: String) -> Result<u32> {
    match month.parse() {
        Ok(num) => {
            if (1..=12).contains(&num) {
                Ok(num)
            } else {
                bail!(r#"month "{month}" not in the range 1 through 12"#)
            }
        }
        _ => {
            let lower = &month.to_lowercase();
            let matches: Vec<_> = MONTH_NAMES
                .iter()
                .enumerate()
                .filter_map(|(i, name)| {
                    if name.to_lowercase().starts_with(lower) {
                        Some(i + 1)
                    } else {
                        None
                    }
                })
                .collect();

            if matches.len() == 1 {
                Ok(matches[0] as u32)
            } else {
                bail!(r#"Invalid month "{month}""#)
            }
        }
    }
}

// --------------------------------------------------
fn last_day_in_month(year: i32, month: u32) -> NaiveDate {
    // The first day of the next month...
    let (y, m) = if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    };

    // ...is preceded by the last day of the original month
    NaiveDate::from_ymd_opt(y, m, 1)
        .unwrap()
        .pred_opt()
        .unwrap()
}

// --------------------------------------------------
fn format_month(
    year: i32,
    month: u32,
    print_year: bool,
    highlight: Option<NaiveDate>,
    monday_first: bool,
) -> Vec<String> {
    let first = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    // Blank days before the 1st: how far into the week it falls
    let offset = if monday_first {
        first.weekday().num_days_from_monday()
    } else {
        first.weekday().num_days_from_sunday()
    };
    let mut days: Vec<String> = (0..offset)
        .map(|_| "  ".to_string()) // two spaces
        .collect();

    let is_today = |day: u32| {
        highlight.is_some_and(|today| {
            year == today.year() && month == today.month() && day == today.day()
        })
    };

    let last = last_day_in_month(year, month);
    days.extend((first.day()..=last.day()).map(|num| {
        let fmt = format!("{num:>2}");
        if is_today(num) {
            // Reverse video, then reset
            format!("\x1b[7m{fmt}\x1b[0m")
        } else {
            fmt
        }
    }));

    let month_name = MONTH_NAMES[month as usize - 1];
    let mut lines = Vec::with_capacity(8);
    lines.push(format!(
        "{:^20}  ", // two trailing spaces
        if print_year {
            format!("{month_name} {year}")
        } else {
            month_name.to_string()
        }
    ));

    lines.push(
        if monday_first {
            "Mo Tu We Th Fr Sa Su  "
        } else {
            "Su Mo Tu We Th Fr Sa  "
        }
        .to_string(), // two trailing spaces
    );

    for week in days.chunks(7) {
        lines.push(format!(
            "{:width$}  ", // two trailing spaces
            week.join(" "),
            width = LINE_WIDTH - 2
        ));
    }

    while lines.len() < 8 {
        lines.push(" ".repeat(LINE_WIDTH));
    }

    lines
}

// --------------------------------------------------
#[cfg(test)]
mod tests {
    use super::{
        format_month, last_day_in_month, parse_month, resolve, Args, Request,
        LINE_WIDTH,
    };
    use chrono::Datelike;
    use chrono::NaiveDate;
    use clap::Parser;

    #[test]
    fn test_resolve() {
        let req = |cli: &[&str]| {
            let mut argv = vec!["calr"];
            argv.extend(cli);
            resolve(Args::try_parse_from(argv).unwrap())
        };
        let ok = |month: Option<&str>, year: Option<i32>, y: bool| Request {
            month: month.map(String::from),
            year,
            show_current_year: y,
            monday: false,
        };

        assert_eq!(req(&[]).unwrap(), ok(None, None, false));
        assert_eq!(req(&["2020"]).unwrap(), ok(None, Some(2020), false));
        assert_eq!(
            req(&["4", "2020"]).unwrap(),
            ok(Some("4"), Some(2020), false)
        );
        assert_eq!(
            req(&["-m", "apr", "2020"]).unwrap(),
            ok(Some("apr"), Some(2020), false)
        );
        assert_eq!(req(&["-m", "apr"]).unwrap(), ok(Some("apr"), None, false));
        assert_eq!(req(&["-y"]).unwrap(), ok(None, None, true));
        assert!(req(&["-M"]).unwrap().monday);
        assert!(req(&["--monday", "4", "2020"]).unwrap().monday);

        // A single value is a year, even if it could be a month.
        assert_eq!(req(&["4"]).unwrap(), ok(None, Some(4), false));

        assert!(req(&["0"]).is_err());
        assert!(req(&["4", "10000"]).is_err());
        assert!(req(&["-y", "2020"]).is_err());
        assert!(req(&["-m", "4", "5", "2020"]).is_err());
    }

    #[test]
    fn test_parse_month() {
        let res = parse_month("1".to_string());
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), 1u32);

        let res = parse_month("12".to_string());
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), 12u32);

        let res = parse_month("jan".to_string());
        assert!(res.is_ok());
        assert_eq!(res.unwrap(), 1u32);

        let res = parse_month("0".to_string());
        assert!(res.is_err());
        assert_eq!(
            res.unwrap_err().to_string(),
            r#"month "0" not in the range 1 through 12"#
        );

        let res = parse_month("13".to_string());
        assert!(res.is_err());
        assert_eq!(
            res.unwrap_err().to_string(),
            r#"month "13" not in the range 1 through 12"#
        );

        let res = parse_month("foo".to_string());
        assert!(res.is_err());
        assert_eq!(res.unwrap_err().to_string(), r#"Invalid month "foo""#);
    }

    #[test]
    fn test_format_month() {
        let leap_february = vec![
            "   February 2020      ",
            "Su Mo Tu We Th Fr Sa  ",
            "                   1  ",
            " 2  3  4  5  6  7  8  ",
            " 9 10 11 12 13 14 15  ",
            "16 17 18 19 20 21 22  ",
            "23 24 25 26 27 28 29  ",
            "                      ",
        ];
        assert_eq!(format_month(2020, 2, true, None, false), leap_february);

        let may = vec![
            "        May           ",
            "Su Mo Tu We Th Fr Sa  ",
            "                1  2  ",
            " 3  4  5  6  7  8  9  ",
            "10 11 12 13 14 15 16  ",
            "17 18 19 20 21 22 23  ",
            "24 25 26 27 28 29 30  ",
            "31                    ",
        ];
        assert_eq!(format_month(2020, 5, false, None, false), may);

        let april_hl = vec![
            "     April 2021       ",
            "Su Mo Tu We Th Fr Sa  ",
            "             1  2  3  ",
            " 4  5  6 \u{1b}[7m 7\u{1b}[0m  8  9 10  ",
            "11 12 13 14 15 16 17  ",
            "18 19 20 21 22 23 24  ",
            "25 26 27 28 29 30     ",
            "                      ",
        ];
        let today = NaiveDate::from_ymd_opt(2021, 4, 7);
        assert_eq!(format_month(2021, 4, true, today, false), april_hl);

        // Today in another month is not highlighted.
        let today = NaiveDate::from_ymd_opt(2021, 5, 7);
        assert_eq!(format_month(2020, 5, false, today, false), may);
    }

    #[test]
    fn test_format_month_monday() {
        // Feb 2020 starts on a Saturday: 5 blanks with Monday first
        let february = vec![
            "   February 2020      ",
            "Mo Tu We Th Fr Sa Su  ",
            "                1  2  ",
            " 3  4  5  6  7  8  9  ",
            "10 11 12 13 14 15 16  ",
            "17 18 19 20 21 22 23  ",
            "24 25 26 27 28 29     ",
            "                      ",
        ];
        assert_eq!(format_month(2020, 2, true, None, true), february);

        // Mar 2020 starts on a Sunday: 6 blanks and a sixth week
        let march = vec![
            "     March 2020       ",
            "Mo Tu We Th Fr Sa Su  ",
            "                   1  ",
            " 2  3  4  5  6  7  8  ",
            " 9 10 11 12 13 14 15  ",
            "16 17 18 19 20 21 22  ",
            "23 24 25 26 27 28 29  ",
            "30 31                 ",
        ];
        assert_eq!(format_month(2020, 3, true, None, true), march);

        // Jun 2020 starts on a Monday: no blanks
        let june = vec![
            "     June 2020        ",
            "Mo Tu We Th Fr Sa Su  ",
            " 1  2  3  4  5  6  7  ",
            " 8  9 10 11 12 13 14  ",
            "15 16 17 18 19 20 21  ",
            "22 23 24 25 26 27 28  ",
            "29 30                 ",
            "                      ",
        ];
        assert_eq!(format_month(2020, 6, true, None, true), june);
    }

    // Reads each printed month back and checks that every day is in the
    // column of its own weekday, as chrono computes it for that date.
    #[test]
    fn test_days_in_weekday_columns() {
        for monday_first in [false, true] {
            for year in [1, 1752, 1900, 2000, 2020, 2024, 2026, 9999] {
                for month in 1..=12 {
                    let lines =
                        format_month(year, month, true, None, monday_first);
                    assert_eq!(lines.len(), 8);
                    let mut seen = 0;
                    for line in &lines[2..] {
                        assert_eq!(line.len(), LINE_WIDTH);
                        for col in 0..7 {
                            let cell = line[col * 3..col * 3 + 2].trim();
                            if cell.is_empty() {
                                continue;
                            }
                            let day: u32 = cell.parse().unwrap();
                            let date =
                                NaiveDate::from_ymd_opt(year, month, day)
                                    .unwrap();
                            let want = if monday_first {
                                date.weekday().num_days_from_monday()
                            } else {
                                date.weekday().num_days_from_sunday()
                            };
                            assert_eq!(
                                col as u32, want,
                                "{year}-{month}-{day}"
                            );
                            seen += 1;
                        }
                    }
                    assert_eq!(seen, last_day_in_month(year, month).day());
                }
            }
        }
    }

    #[test]
    fn test_last_day_in_month() {
        assert_eq!(
            last_day_in_month(2020, 1),
            NaiveDate::from_ymd_opt(2020, 1, 31).unwrap()
        );
        assert_eq!(
            last_day_in_month(2020, 2),
            NaiveDate::from_ymd_opt(2020, 2, 29).unwrap()
        );
        assert_eq!(
            last_day_in_month(2020, 4),
            NaiveDate::from_ymd_opt(2020, 4, 30).unwrap()
        );
    }
}
