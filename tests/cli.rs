use anyhow::Result;
use assert_cmd::Command;
use chrono::{Datelike, Local};
use predicates::prelude::*;
use pretty_assertions::assert_eq;
use std::fs;

const PRG: &str = "calr";

// --------------------------------------------------
#[test]
fn dies_year_0() -> Result<()> {
    Command::cargo_bin(PRG)?.arg("0").assert().failure().stderr(
        predicate::str::contains(
            "error: invalid value '0' for '[YEAR]': 0 is not in 1..=9999",
        ),
    );
    Ok(())
}

// --------------------------------------------------
#[test]
fn dies_year_10000() -> Result<()> {
    Command::cargo_bin(PRG)?
        .arg("10000")
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "error: invalid value \'10000\' \
                for \'[YEAR]\': 10000 is not in 1..=9999",
        ));
    Ok(())
}

// --------------------------------------------------
#[test]
fn dies_invalid_year() -> Result<()> {
    Command::cargo_bin(PRG)?
        .arg("foo")
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "error: invalid value \'foo\' for \'[YEAR]\': \
                invalid digit found in string",
        ));
    Ok(())
}

// --------------------------------------------------
#[test]
fn dies_month_0() -> Result<()> {
    let output = Command::cargo_bin(PRG)?
        .args(["-m", "0"])
        .output()
        .expect("fail");
    assert!(!output.status.success());

    let stdout = String::from_utf8(output.stdout).expect("invalid UTF-8");
    assert_eq!(stdout, "");

    let stderr = String::from_utf8(output.stderr).expect("invalid UTF-8");
    assert_eq!(stderr.trim(), r#"month "0" not in the range 1 through 12"#);

    Ok(())
}

// --------------------------------------------------
#[test]
fn dies_month_13() -> Result<()> {
    let output = Command::cargo_bin(PRG)?
        .args(["-m", "13"])
        .output()
        .expect("fail");
    assert!(!output.status.success());

    let stderr = String::from_utf8(output.stderr).expect("invalid UTF-8");
    assert_eq!(stderr.trim(), r#"month "13" not in the range 1 through 12"#);
    Ok(())
}

// --------------------------------------------------
#[test]
fn dies_invalid_month() -> Result<()> {
    let output = Command::cargo_bin(PRG)?
        .args(["-m", "foo"])
        .output()
        .expect("fail");
    assert!(!output.status.success());

    let stderr = String::from_utf8(output.stderr).expect("invalid UTF-8");
    assert_eq!(stderr.trim(), r#"Invalid month "foo""#);
    Ok(())
}

// --------------------------------------------------
#[test]
fn dies_y_and_month() -> Result<()> {
    let expected = "the argument '-m <MONTH>' cannot be used with '--year'";
    Command::cargo_bin(PRG)?
        .args(["-m", "1", "-y"])
        .assert()
        .failure()
        .stderr(predicate::str::contains(expected));
    Ok(())
}

// --------------------------------------------------
#[test]
fn dies_y_and_year() -> Result<()> {
    let expected = "the argument '--year' cannot be used with '[YEAR]'";
    Command::cargo_bin(PRG)?
        .args(["-y", "2000"])
        .assert()
        .failure()
        .stderr(predicate::str::contains(expected));
    Ok(())
}

// --------------------------------------------------
#[test]
fn month_num() -> Result<()> {
    let expected = &[
        ("1", "January"),
        ("2", "February"),
        ("3", "March"),
        ("4", "April"),
        ("5", "May"),
        ("6", "June"),
        ("7", "July"),
        ("8", "August"),
        ("9", "September"),
        ("10", "October"),
        ("11", "November"),
        ("12", "December"),
    ];

    for (num, month) in expected {
        Command::cargo_bin(PRG)?
            .args(["-m", num])
            .assert()
            .success()
            .stdout(predicates::str::contains(month.to_string()));
    }
    Ok(())
}

// --------------------------------------------------
#[test]
fn partial_month() -> Result<()> {
    let expected = &[
        ("ja", "January"),
        ("f", "February"),
        ("mar", "March"),
        ("ap", "April"),
        ("may", "May"),
        ("jun", "June"),
        ("jul", "July"),
        ("au", "August"),
        ("s", "September"),
        ("n", "November"),
        ("d", "December"),
    ];

    for (arg, month) in expected {
        Command::cargo_bin(PRG)?
            .args(["-m", arg])
            .assert()
            .success()
            .stdout(predicates::str::contains(month.to_string()));
    }
    Ok(())
}

// --------------------------------------------------
#[test]
fn monday_first() -> Result<()> {
    run(&["-M", "2", "2020"], "tests/expected/2-2020-monday.txt")?;
    run(
        &["--monday", "-m", "feb", "2020"],
        "tests/expected/2-2020-monday.txt",
    )?;
    run(&["2020", "-M"], "tests/expected/2020-monday.txt")
}

// --------------------------------------------------
fn run(args: &[&str], expected_file: &str) -> Result<()> {
    let expected = fs::read_to_string(expected_file)?;
    let output = Command::cargo_bin(PRG)?.args(args).output().expect("fail");
    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).expect("invalid UTF-8");
    assert_eq!(stdout, expected);
    Ok(())
}

// --------------------------------------------------
#[test]
fn default_one_month() -> Result<()> {
    let stdout = run_args(&[])?;
    let lines: Vec<_> = stdout.split('\n').collect();
    assert_eq!(lines.len(), 9);
    assert_eq!(lines[0].len(), 22);

    // The current month, as if given with -m and the year
    let today = Local::now().date_naive();
    let month = today.month().to_string();
    let year = today.year().to_string();
    assert_eq!(stdout, run_args(&["-m", &month, &year])?);
    Ok(())
}

// --------------------------------------------------
// Today is highlighted only on a terminal; the tests' output is a pipe.
#[test]
fn no_highlight_when_piped() -> Result<()> {
    for args in [&[][..], &["-y"][..]] {
        assert!(!run_args(args)?.contains('\x1b'));
    }
    Ok(())
}

// --------------------------------------------------
fn run_args(args: &[&str]) -> Result<String> {
    let output = Command::cargo_bin(PRG)?.args(args).output()?;
    assert!(output.status.success());
    Ok(String::from_utf8(output.stdout)?)
}

// --------------------------------------------------
#[test]
fn test_2_2020_leap_year() -> Result<()> {
    run(&["-m", "2", "2020"], "tests/expected/2-2020.txt")
}

// --------------------------------------------------
#[test]
fn test_4_2020() -> Result<()> {
    run(&["-m", "4", "2020"], "tests/expected/4-2020.txt")
}

// --------------------------------------------------
#[test]
fn test_april_2020() -> Result<()> {
    run(&["2020", "-m", "april"], "tests/expected/4-2020.txt")
}

// --------------------------------------------------
#[test]
fn test_2020() -> Result<()> {
    run(&["2020"], "tests/expected/2020.txt")
}

// --------------------------------------------------
#[test]
fn year() -> Result<()> {
    let stdout = run_args(&["-y"])?;
    let lines: Vec<&str> = stdout.split('\n').collect();
    assert_eq!(lines.len(), 37);

    // The current year, as if given
    let year = Local::now().year().to_string();
    assert_eq!(stdout, run_args(&[&year])?);
    Ok(())
}

// --------------------------------------------------
// As in cal, two values are the month and the year.
#[test]
fn positional_month() -> Result<()> {
    run(&["4", "2020"], "tests/expected/4-2020.txt")?;
    run(&["april", "2020"], "tests/expected/4-2020.txt")?;
    run(&["Feb", "2020"], "tests/expected/2-2020.txt")
}

// --------------------------------------------------
#[test]
fn dies_positional_bad_month() -> Result<()> {
    Command::cargo_bin(PRG)?
        .args(["13", "2020"])
        .assert()
        .failure()
        .code(1)
        .stderr("month \"13\" not in the range 1 through 12\n");
    Command::cargo_bin(PRG)?
        .args(["ju", "2020"])
        .assert()
        .failure()
        .code(1)
        .stderr("Invalid month \"ju\"\n");
    Ok(())
}

// --------------------------------------------------
#[test]
fn dies_positional_bad_year() -> Result<()> {
    Command::cargo_bin(PRG)?
        .args(["4", "0"])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains(
            "error: invalid value '0' for '[YEAR]': 0 is not in 1..=9999",
        ));
    Ok(())
}

// --------------------------------------------------
#[test]
fn dies_month_twice() -> Result<()> {
    Command::cargo_bin(PRG)?
        .args(["-m", "4", "5", "2020"])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains(
            "the argument '-m <MONTH>' cannot be used with '[MONTH]'",
        ));
    Ok(())
}

// --------------------------------------------------
#[test]
fn dies_y_and_month_year() -> Result<()> {
    Command::cargo_bin(PRG)?
        .args(["-y", "4", "2020"])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains(
            "the argument '--year' cannot be used with '[YEAR]'",
        ));
    Ok(())
}

// --------------------------------------------------
#[test]
fn dies_too_many_values() -> Result<()> {
    Command::cargo_bin(PRG)?
        .args(["1", "2", "3"])
        .assert()
        .failure()
        .code(2)
        .stderr(predicate::str::contains("unexpected argument '3' found"));
    Ok(())
}

// --------------------------------------------------
// The expected files come from macOS cal (mk-outs.sh)
#[test]
fn three_months() -> Result<()> {
    run(&["-3", "1", "2020"], "tests/expected/3-1-2020.txt")?;
    run(&["-3", "6", "2020"], "tests/expected/3-6-2020.txt")?;
    run(
        &["--three", "-m", "dec", "2020"],
        "tests/expected/3-12-2020.txt",
    )?;
    // -3 is -B 1 -A 1
    run(
        &["-B", "1", "-A", "1", "1", "2020"],
        "tests/expected/3-1-2020.txt",
    )
}

// --------------------------------------------------
#[test]
fn months_before_and_after() -> Result<()> {
    run(&["-A", "3", "6", "2020"], "tests/expected/A3-6-2020.txt")?;
    run(
        &["-B", "1", "-A", "1", "2", "2020"],
        "tests/expected/B1-A1-2-2020.txt",
    )?;
    run(
        &["--after", "12", "1", "2020"],
        "tests/expected/A12-1-2020.txt",
    )?;
    run(&["-A", "4", "10", "2020"], "tests/expected/A4-10-2020.txt")?;
    // With a year alone, -A counts from January...
    run(&["-A", "2", "2020"], "tests/expected/A2-2020.txt")?;
    // ...and -B adds months before the whole year
    run(&["--before", "2", "2020"], "tests/expected/B2-2020.txt")
}

// --------------------------------------------------
#[test]
fn three_months_default() -> Result<()> {
    let stdout = run_args(&["-3"])?;
    let lines: Vec<_> = stdout.split('\n').collect();
    assert_eq!(lines.len(), 9);
    assert_eq!(lines[0].len(), 3 * 22);
    assert_eq!(stdout, run_args(&["-B", "1", "-A", "1"])?);
    Ok(())
}

// --------------------------------------------------
#[test]
fn week_numbers() -> Result<()> {
    run(&["-w", "1", "2021"], "tests/expected/1-2021-weeks.txt")?;
    // -w starts weeks on Monday with or without -M
    run(
        &["-w", "-M", "1", "2021"],
        "tests/expected/1-2021-weeks.txt",
    )?;
    run(
        &["--week-numbers", "-3", "1", "2021"],
        "tests/expected/3-1-2021-weeks.txt",
    )
}

// --------------------------------------------------
#[test]
fn dies_bad_after_before() -> Result<()> {
    for (args, expected) in [
        (
            ["-A", "0"],
            "error: invalid value '0' for '--after <MONTHS>'",
        ),
        (
            ["-B", "x"],
            "error: invalid value 'x' for '--before <MONTHS>'",
        ),
    ] {
        Command::cargo_bin(PRG)?
            .args(args)
            .assert()
            .failure()
            .code(2)
            .stderr(predicate::str::contains(expected));
    }
    Ok(())
}

// --------------------------------------------------
#[test]
fn dies_three_with_conflicts() -> Result<()> {
    for (args, expected) in [
        (&["-3", "-A", "1"][..], "'--three' cannot be used with"),
        (&["-3", "-B", "1"][..], "'--three' cannot be used with"),
        (&["-y", "-3"][..], "'--year' cannot be used with"),
        (&["-y", "-A", "2"][..], "'--year' cannot be used with"),
        (
            &["-3", "2020"][..],
            "the argument '--three' cannot be used with '[YEAR]' \
                without a month",
        ),
    ] {
        Command::cargo_bin(PRG)?
            .args(args)
            .assert()
            .failure()
            .code(2)
            .stderr(predicate::str::contains(expected));
    }
    Ok(())
}

// --------------------------------------------------
#[test]
fn dies_out_of_range() -> Result<()> {
    for args in [&["-B", "1", "1", "1"][..], &["-3", "12", "9999"][..]] {
        Command::cargo_bin(PRG)?
            .args(args)
            .assert()
            .failure()
            .code(1)
            .stderr(
                "cannot show months before January 1 or after December \
                    9999\n",
            );
    }
    Ok(())
}
