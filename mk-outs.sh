#!/usr/bin/env bash

OUTDIR="tests/expected"
[[ ! -d "$OUTDIR" ]] && mkdir -p "$OUTDIR"

cal 2020 > $OUTDIR/2020.txt
cal 2 2020 > $OUTDIR/2-2020.txt
cal 4 2020 > $OUTDIR/4-2020.txt
cal 5 2020 > $OUTDIR/5-2020.txt

# cal on macOS cannot start weeks on Monday, so the *-monday.txt files
# were written by `calr -M` and checked by hand. The unit test
# test_days_in_weekday_columns checks every day's column against chrono.
# Do not regenerate them here.
