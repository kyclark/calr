#!/usr/bin/env bash

OUTDIR="tests/expected"
[[ ! -d "$OUTDIR" ]] && mkdir -p "$OUTDIR"

cal 2020 > $OUTDIR/2020.txt
cal 2 2020 > $OUTDIR/2-2020.txt
cal 4 2020 > $OUTDIR/4-2020.txt
cal 5 2020 > $OUTDIR/5-2020.txt

# -3, -A and -B. A range that starts in January, April, July, or October
# and has at least 3 months gets cal's year header.
cal -3 1 2020 > $OUTDIR/3-1-2020.txt
cal -3 6 2020 > $OUTDIR/3-6-2020.txt
cal -3 12 2020 > $OUTDIR/3-12-2020.txt
cal -A 3 6 2020 > $OUTDIR/A3-6-2020.txt
cal -B 1 -A 1 2 2020 > $OUTDIR/B1-A1-2-2020.txt
cal -A 12 1 2020 > $OUTDIR/A12-1-2020.txt
cal -A 4 10 2020 > $OUTDIR/A4-10-2020.txt
cal -A 2 2020 > $OUTDIR/A2-2020.txt
cal -B 2 2020 > $OUTDIR/B2-2020.txt

# cal on macOS cannot start weeks on Monday or number weeks, so the
# *-monday.txt and *-weeks.txt files were written by `calr -M` and
# `calr -w` and checked by hand. The unit test
# test_days_in_weekday_columns checks every day's column against chrono,
# and test_week_numbers_match_chrono every week number.
# Do not regenerate them here.
