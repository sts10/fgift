use crate::reader::read_file;
use clap::Parser;
use fgift::*;
use std::error::Error;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
pub mod writer;
use crate::writer::create_destination;

/// Family Gift List Maker
#[derive(Parser, Debug)]
#[clap(version, name = "fgift")]
struct Args {
    /// Prints verbose output, including parameters as received. Can
    /// accept either one or two count.
    #[clap(short = 'v', long = "verbose", action = clap::ArgAction::Count)]
    verbose: u8,

    /// Optionally provide file with previous years giving
    #[clap(short = 'p', long = "previous")]
    previous_years_file: Option<PathBuf>,

    /// Only consider the first N lines of the previous years file
    #[clap(long, value_name = "N", requires = "previous_years_file")]
    lines_back: Option<usize>,

    /// Optionally provide file with special requests (assignments that _must_ be made)
    #[clap(short = 's', long = "special")]
    special_requests_file: Option<PathBuf>,

    /// Print assignments to a file, rather than to the terminal
    #[clap(short = 'o', long = "output")]
    output: Option<String>,

    /// File containing names and family information. Can be CSV or JSON file.
    #[clap(name = "NAMES FILE")]
    names_file: PathBuf,
}

fn main() -> ExitCode {
    match run(Args::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("fgift: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(opt: Args) -> Result<(), Box<dyn Error>> {
    let names =
        read_file(&opt.names_file).map_err(|e| format!("{}: {e}", opt.names_file.display()))?;
    let persons = shuffle_persons(make_persons(names));

    let read_lines = |path: &PathBuf, limit| {
        read_by_line_with_limit(path, limit).map_err(|e| format!("{}: {e}", path.display()))
    };
    let special_requests = opt
        .special_requests_file
        .as_ref()
        .map(|path| read_lines(path, None))
        .transpose()?;
    let previous_years_giving = opt
        .previous_years_file
        .as_ref()
        .map(|path| read_lines(path, opt.lines_back))
        .transpose()?
        .unwrap_or_default();

    if opt.verbose >= 2 {
        writeln!(io::stdout(), "Parameters received: {:?}", opt)?;
    }

    let assignment_pairs = loop {
        if let Some(pairs) = find_gift_givers(&persons, &previous_years_giving, &special_requests)?
        {
            break pairs;
        }
        if opt.verbose >= 2 {
            eprintln!(
                "\n------------------\nGot a bad solution. Going to try again.\n------------------\n"
            );
        }
    };

    if !verify_assignments(&persons, &assignment_pairs) {
        return Err("Unable to verify that everyone gives and receives.".into());
    }

    // Only open or truncate the output after all input and assignments have been checked.
    let path = opt.output.as_deref();
    let output_error = |e| format!("{}: {e}", path.unwrap_or("stdout"));
    let Some(mut dest) = create_destination(path).map_err(output_error)? else {
        return Ok(());
    };

    if opt.verbose >= 1 {
        writeln!(
            io::stdout(),
            "Assignments have been verified ({} persons, {} assignment pairs, and all give and all receive)\n",
            persons.len(),
            assignment_pairs.len()
        )?;
    }

    // Sort list alphabetically to cover evidence of special requests
    for assignment in sort_assignments_alphabetically(assignment_pairs) {
        writeln!(
            dest,
            "{} gives to {}",
            assignment.giver.name, assignment.receiver.name
        )
        .map_err(output_error)?;
    }

    if opt.verbose >= 2 {
        writeln!(io::stdout(), "------------------\nDone!")?;
    }
    Ok(())
}
