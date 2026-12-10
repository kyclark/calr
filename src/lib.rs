use anyhow::{bail, Result};
use chrono::{Datelike, Local, NaiveDate};
use clap::{
    builder::TypedValueParser, error::ErrorKind, CommandFactory, Parser,
};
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
    #[arg(
        short('y'),
        long("year"),
        conflicts_with_all(["month", "three", "after", "before"])
    )]
    show_current_year: bool,

    /// Show the previous, current, and next month
    #[arg(short('3'), long, conflicts_with_all(["after", "before"]))]
    three: bool,

    /// Also show this many months after
    #[arg(
        short('A'),
        long,
        value_name = "MONTHS",
        value_parser = clap::value_parser!(u32).range(1..)
    )]
    after: Option<u32>,

    /// Also show this many months before
    #[arg(
        short('B'),
        long,
        value_name = "MONTHS",
        value_parser = clap::value_parser!(u32).range(1..)
    )]
    before: Option<u32>,

    /// Start weeks on Monday instead of Sunday
    #[arg(short = 'M', long)]
    monday: bool,

    /// Show ISO 8601 week numbers; weeks start on Monday
    #[arg(short = 'w', long)]
    week_numbers: bool,
}

/// What to show, from the arguments
#[derive(Debug, PartialEq)]
struct Request {
    /// Not yet checked, so that a bad month is reported like one from -m
    month: Option<String>,
    year: Option<i32>,
    show_current_year: bool,
    /// Months to show before the month (-B, or 1 for -3)
    before: Option<u32>,
    /// Months to show after the month (-A, or 1 for -3)
    after: Option<u32>,
    monday: bool,
    week_numbers: bool,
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
    // As in cal: -3 is about a month, so a year alone is refused
    if args.three && year.is_some() && month.is_none() && args.month.is_none() {
        return Err(cmd.clone().error(
            ErrorKind::ArgumentConflict,
            "the argument '--three' cannot be used with '[YEAR]' \
                without a month",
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

    let (before, after) = if args.three {
        (Some(1), Some(1))
    } else {
        (args.before, args.after)
    };

    Ok(Request {
        month: args.month.or(month),
        year,
        show_current_year: args.show_current_year,
        before,
        after,
        // ISO weeks start on Monday, so each row is one numbered week
        monday: args.monday || args.week_numbers,
        week_numbers: args.week_numbers,
    })
}

const LINE_WIDTH: usize = 22;
/// Width of the week number column that -w puts before each month
const WEEK_WIDTH: usize = 3;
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

/// How each month is drawn
#[derive(Clone, Copy, Debug, Default)]
struct Style {
    /// The day to show in reverse video, if any
    highlight: Option<NaiveDate>,
    monday_first: bool,
    /// Put the ISO week number before each week; needs `monday_first`
    week_numbers: bool,
}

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
    let month = args.month.map(parse_month).transpose()?;

    // The month the range is built around, and how many months follow it
    // unless -A says. As in cal, a year alone starts in January and shows
    // the whole year, but -A still sets how many months follow.
    let (year, month, follow) = match (month, args.year) {
        _ if args.show_current_year => (today.year(), 1, 11),
        (Some(month), year) => (year.unwrap_or(today.year()), month, 0),
        (None, Some(year)) => (year, 1, 11),
        (None, None) => (today.year(), today.month(), 0),
    };
    let months = month_range(
        year,
        month,
        args.before.unwrap_or(0),
        args.after.unwrap_or(follow),
    )?;

    // Like cal, highlight today only on a terminal, so piped or saved
    // output has no escape codes. NO_COLOR (https://no-color.org) turns
    // it off.
    let highlight = (io::stdout().is_terminal()
        && env::var_os("NO_COLOR").is_none_or(|v| v.is_empty()))
    .then_some(today);

    let style = Style {
        highlight,
        monday_first: args.monday,
        week_numbers: args.week_numbers,
    };
    println!("{}", format_months(&months, style).join("\n"));

    Ok(())
}

// --------------------------------------------------
/// The months from `before` months before the given one to `after` months
/// after it, as (year, month). Years outside 1-9999 are refused, as for
/// a year given on the command line.
fn month_range(
    year: i32,
    month: u32,
    before: u32,
    after: u32,
) -> Result<Vec<(i32, u32)>> {
    // Months counted from January of year 0
    let index = i64::from(year) * 12 + i64::from(month) - 1;
    let first = index - i64::from(before);
    let last = index + i64::from(after);
    if first < 12 || last >= 10000 * 12 {
        bail!("cannot show months before January 1 or after December 9999");
    }

    // Both fit: years 1-9999 and months 1-12
    Ok((first..=last)
        .map(|i| ((i / 12) as i32, (i % 12) as u32 + 1))
        .collect())
}

// --------------------------------------------------
/// Lays out months three to a row, as cal does. A range that starts a
/// row of the year view (January, April, July, or October) and fills a
/// row has each year's number above its rows and the month names alone;
/// otherwise every month is titled with its year.
fn format_months(months: &[(i32, u32)], style: Style) -> Vec<String> {
    let year_headers = months.len() >= 3 && months[0].1 % 3 == 1;
    // cal centres the year in the first 60 columns, rounding left: 2020
    // ends at column 32, and 10 at column 31. -w moves the middle month
    // 6 columns to the right, so the year moves with it.
    let year_line = |year: i32| {
        let year = year.to_string();
        let shift = if style.week_numbers {
            2 * WEEK_WIDTH
        } else {
            0
        };
        format!("{}{year}", " ".repeat((60 - year.len()) / 2 + shift))
    };

    let mut lines = vec![];
    let mut shown_year = None;
    // With year headers, each row of three is a quarter of one year
    for (i, row) in months.chunks(3).enumerate() {
        if i > 0 {
            lines.push(String::new());
        }
        let year = row[0].0;
        if year_headers && shown_year != Some(year) {
            lines.push(year_line(year));
            shown_year = Some(year);
        }

        let formatted: Vec<_> = row
            .iter()
            .map(|&(year, month)| {
                format_month(year, month, !year_headers, style)
            })
            .collect();
        for n in 0..formatted[0].len() {
            lines.push(formatted.iter().map(|m| m[n].as_str()).collect());
        }
    }

    lines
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
/// One month as 8 lines of 22 columns (25 with week numbers): the title,
/// the day names, and up to 6 weeks, padded with blank lines.
fn format_month(
    year: i32,
    month: u32,
    print_year: bool,
    style: Style,
) -> Vec<String> {
    debug_assert!(!style.week_numbers || style.monday_first);
    let first = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    // Blank days before the 1st: how far into the week it falls
    let offset = if style.monday_first {
        first.weekday().num_days_from_monday()
    } else {
        first.weekday().num_days_from_sunday()
    };
    let mut days: Vec<String> = (0..offset)
        .map(|_| "  ".to_string()) // two spaces
        .collect();

    let is_today = |day: u32| {
        style.highlight.is_some_and(|today| {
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

    // The week number column, blank but for the weeks themselves
    let margin = if style.week_numbers {
        " ".repeat(WEEK_WIDTH)
    } else {
        String::new()
    };

    let month_name = MONTH_NAMES[month as usize - 1];
    let mut lines = Vec::with_capacity(8);
    lines.push(format!(
        "{margin}{:^20}  ", // two trailing spaces
        if print_year {
            format!("{month_name} {year}")
        } else {
            month_name.to_string()
        }
    ));

    lines.push(format!(
        "{margin}{}",
        if style.monday_first {
            "Mo Tu We Th Fr Sa Su  "
        } else {
            "Su Mo Tu We Th Fr Sa  "
        } // two trailing spaces
    ));

    for (i, week) in days.chunks(7).enumerate() {
        let number = if style.week_numbers {
            // Any day of the row gives its week: take the first one
            let day = (i as u32 * 7 + 1).saturating_sub(offset).max(1);
            let date = NaiveDate::from_ymd_opt(year, month, day).unwrap();
            format!("{:>2} ", date.iso_week().week())
        } else {
            String::new()
        };
        lines.push(format!(
            "{number}{:width$}  ", // two trailing spaces
            week.join(" "),
            width = LINE_WIDTH - 2
        ));
    }

    while lines.len() < 8 {
        lines.push(format!("{margin}{}", " ".repeat(LINE_WIDTH)));
    }

    lines
}

// --------------------------------------------------
#[cfg(test)]
mod tests {
    use super::{
        format_month, format_months, last_day_in_month, month_range,
        parse_month, resolve, Args, Request, Style, LINE_WIDTH, WEEK_WIDTH,
    };
    use chrono::Datelike;
    use chrono::NaiveDate;
    use clap::Parser;

    #[test]
    fn test_resolve() {
        let req = |cli: &[&str]| {
            let mut argv = vec!["calr"];
            argv.extend(cli);
            // clap itself refuses some; resolve() the rest
            Args::try_parse_from(argv).and_then(resolve)
        };
        let ok = |month: Option<&str>, year: Option<i32>, y: bool| Request {
            month: month.map(String::from),
            year,
            show_current_year: y,
            before: None,
            after: None,
            monday: false,
            week_numbers: false,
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

        // -3 is -B 1 -A 1
        let three = req(&["-3", "6", "2020"]).unwrap();
        assert_eq!((three.before, three.after), (Some(1), Some(1)));
        assert_eq!(three.month.as_deref(), Some("6"));
        let three = req(&["--three", "-m", "6", "2020"]).unwrap();
        assert_eq!((three.before, three.after), (Some(1), Some(1)));
        assert!(req(&["-3"]).is_ok());
        // ...but a year alone with -3 is refused, as in cal
        assert!(req(&["-3", "2020"]).is_err());

        let range = req(&["-A", "2", "-B", "3", "6", "2020"]).unwrap();
        assert_eq!((range.before, range.after), (Some(3), Some(2)));
        let range = req(&["--after", "2", "2020"]).unwrap();
        assert_eq!((range.before, range.after), (None, Some(2)));
        assert!(req(&["-A", "0"]).is_err());
        assert!(req(&["-B", "-1"]).is_err());
        assert!(req(&["-A", "x"]).is_err());

        // What cal refuses together
        assert!(req(&["-3", "-A", "1"]).is_err());
        assert!(req(&["-3", "-B", "1"]).is_err());
        assert!(req(&["-y", "-3"]).is_err());
        assert!(req(&["-y", "-A", "1"]).is_err());
        assert!(req(&["-y", "-B", "1"]).is_err());

        // -w turns on Monday-first weeks
        let weeks = req(&["-w"]).unwrap();
        assert!(weeks.week_numbers && weeks.monday);
        let weeks = req(&["--week-numbers", "-M"]).unwrap();
        assert!(weeks.week_numbers && weeks.monday);
        assert!(!req(&["-M"]).unwrap().week_numbers);
    }

    #[test]
    fn test_month_range() {
        assert_eq!(
            month_range(2020, 1, 1, 1).unwrap(),
            vec![(2019, 12), (2020, 1), (2020, 2)]
        );
        assert_eq!(
            month_range(2020, 12, 0, 2).unwrap(),
            vec![(2020, 12), (2021, 1), (2021, 2)]
        );
        assert_eq!(month_range(2020, 6, 0, 0).unwrap(), vec![(2020, 6)]);
        assert_eq!(month_range(2020, 3, 14, 0).unwrap()[0], (2019, 1));
        assert_eq!(month_range(2020, 1, 0, 11).unwrap().len(), 12);

        // Years 1-9999 only, as for a year argument
        assert_eq!(month_range(1, 1, 0, 0).unwrap(), vec![(1, 1)]);
        assert_eq!(month_range(9999, 12, 0, 0).unwrap(), vec![(9999, 12)]);
        assert!(month_range(1, 1, 1, 0).is_err());
        assert!(month_range(9999, 12, 0, 1).is_err());
        assert!(month_range(5000, 6, u32::MAX, u32::MAX).is_err());
    }

    // The year above the rows, as cal shows it: only for a range that
    // starts a row of the year view and fills one row.
    #[test]
    fn test_format_months_year_headers() {
        let years = |year, month, before, after| -> Vec<String> {
            let months = month_range(year, month, before, after).unwrap();
            format_months(&months, Style::default())
                .into_iter()
                // Month lines all end in two spaces; the year's does not
                .filter(|line| !line.is_empty() && !line.ends_with(' '))
                .map(|line| line.trim().to_string())
                .collect()
        };
        assert_eq!(years(2020, 1, 0, 1), Vec::<String>::new());
        assert_eq!(years(2020, 1, 0, 2), ["2020"]);
        assert_eq!(years(2020, 2, 0, 5), Vec::<String>::new());
        assert_eq!(years(2020, 1, 1, 1), Vec::<String>::new());
        assert_eq!(years(2020, 3, 2, 0), ["2020"]);
        assert_eq!(years(2020, 10, 0, 3), ["2020", "2021"]);
        assert_eq!(years(2020, 1, 0, 12), ["2020", "2021"]);
        assert_eq!(years(2020, 4, 0, 11), ["2020", "2021"]);
        assert_eq!(years(2020, 7, 0, 7), ["2020", "2021"]);
        assert_eq!(years(2020, 10, 0, 15), ["2020", "2021", "2022"]);
        assert_eq!(years(2020, 11, 0, 15), Vec::<String>::new());

        // The whole year is the same as before: header, 4 rows of 8 lines
        let year = format_months(
            &month_range(2020, 1, 0, 11).unwrap(),
            Style::default(),
        );
        assert_eq!(year.len(), 1 + 4 * 8 + 3);
        assert_eq!(year[0], format!("{:>32}", 2020));

        // As in cal, the year is centred, not right-aligned
        let first_line = |year| {
            format_months(
                &month_range(year, 1, 0, 11).unwrap(),
                Style::default(),
            )[0]
            .clone()
        };
        assert_eq!(first_line(1), format!("{}1", " ".repeat(29)));
        assert_eq!(first_line(10), format!("{}10", " ".repeat(29)));
        assert_eq!(first_line(999), format!("{}999", " ".repeat(28)));
        assert_eq!(first_line(9999), format!("{}9999", " ".repeat(28)));

        // A short last row is only as wide as its months
        let lines = format_months(
            &month_range(2020, 6, 0, 3).unwrap(),
            Style::default(),
        );
        assert_eq!(lines.len(), 8 + 1 + 8);
        assert_eq!(lines[0].len(), 3 * LINE_WIDTH);
        assert_eq!(lines[9], "   September 2020     ");
    }

    #[test]
    fn test_format_month_week_numbers() {
        // 2021-01-01 is a Friday in week 53 of 2020
        let january = vec![
            "       January 2021      ",
            "   Mo Tu We Th Fr Sa Su  ",
            "53              1  2  3  ",
            " 1  4  5  6  7  8  9 10  ",
            " 2 11 12 13 14 15 16 17  ",
            " 3 18 19 20 21 22 23 24  ",
            " 4 25 26 27 28 29 30 31  ",
            "                         ",
        ];
        let weeks = Style {
            week_numbers: true,
            ..style(None, true)
        };
        assert_eq!(format_month(2021, 1, true, weeks), january);

        // 2024-12-30 is a Monday in week 1 of 2025
        let december = vec![
            "         December        ",
            "   Mo Tu We Th Fr Sa Su  ",
            "48                    1  ",
            "49  2  3  4  5  6  7  8  ",
            "50  9 10 11 12 13 14 15  ",
            "51 16 17 18 19 20 21 22  ",
            "52 23 24 25 26 27 28 29  ",
            " 1 30 31                 ",
        ];
        assert_eq!(format_month(2024, 12, false, weeks), december);
    }

    // Reads each printed week back and checks its number against chrono's
    // ISO week for every day in it.
    #[test]
    fn test_week_numbers_match_chrono() {
        let weeks = Style {
            week_numbers: true,
            ..style(None, true)
        };
        for year in [1, 1752, 1900, 2000, 2004, 2020, 2021, 2026, 9999] {
            for month in 1..=12 {
                let lines = format_month(year, month, true, weeks);
                assert_eq!(lines.len(), 8);
                let mut seen = 0;
                for line in &lines {
                    assert_eq!(line.len(), WEEK_WIDTH + LINE_WIDTH);
                }
                for line in &lines[2..] {
                    let number = line[..2].trim();
                    let days: Vec<u32> = line[WEEK_WIDTH..]
                        .split_whitespace()
                        .map(|day| day.parse().unwrap())
                        .collect();
                    assert_eq!(number.is_empty(), days.is_empty());
                    for day in days {
                        let date =
                            NaiveDate::from_ymd_opt(year, month, day).unwrap();
                        assert_eq!(
                            number,
                            date.iso_week().week().to_string(),
                            "{date}"
                        );
                        seen += 1;
                    }
                }
                assert_eq!(seen, last_day_in_month(year, month).day());
            }
        }
    }

    fn style(highlight: Option<NaiveDate>, monday_first: bool) -> Style {
        Style {
            highlight,
            monday_first,
            week_numbers: false,
        }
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
        assert_eq!(
            format_month(2020, 2, true, style(None, false)),
            leap_february
        );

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
        assert_eq!(format_month(2020, 5, false, style(None, false)), may);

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
        assert_eq!(format_month(2021, 4, true, style(today, false)), april_hl);

        // Today in another month is not highlighted.
        let today = NaiveDate::from_ymd_opt(2021, 5, 7);
        assert_eq!(format_month(2020, 5, false, style(today, false)), may);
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
        assert_eq!(format_month(2020, 2, true, style(None, true)), february);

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
        assert_eq!(format_month(2020, 3, true, style(None, true)), march);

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
        assert_eq!(format_month(2020, 6, true, style(None, true)), june);
    }

    // Reads each printed month back and checks that every day is in the
    // column of its own weekday, as chrono computes it for that date.
    #[test]
    fn test_days_in_weekday_columns() {
        for monday_first in [false, true] {
            for year in [1, 1752, 1900, 2000, 2020, 2024, 2026, 9999] {
                for month in 1..=12 {
                    let lines = format_month(
                        year,
                        month,
                        true,
                        style(None, monday_first),
                    );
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
