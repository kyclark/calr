use calr::{run, Args};
use clap::Parser;
use std::process::ExitCode;

// --------------------------------------------------
fn main() -> ExitCode {
    run(Args::parse())
}
