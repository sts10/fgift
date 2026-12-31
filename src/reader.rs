use serde::Deserialize;
use std::fs::File;
use std::io::{self, BufReader};
use std::path::Path;

/// This exists just to serialize the inputted JSON file
#[derive(Deserialize, Debug)]
pub struct Names {
    pub names: Vec<Vec<String>>,
}

/// Read NAMES file. Can handle either CSV or JSON. It tells the difference based solely on the
/// file extension.
pub fn read_file(names_file: &Path) -> io::Result<Vec<Vec<String>>> {
    match names_file.extension() {
        Some(ext) if ext.eq_ignore_ascii_case("csv") => read_csv(names_file),
        Some(ext) if ext.eq_ignore_ascii_case("json") => read_json(names_file),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Expected a .csv or .json names file",
        )),
    }
}

/// Read inputted CSV file
fn read_csv(file_path: &Path) -> io::Result<Vec<Vec<String>>> {
    let mut names: Vec<Vec<String>> = Vec::new();

    let file = File::open(file_path)?;
    let mut rdr = csv::Reader::from_reader(file);
    // Loop over each "record", or row in the CSV file
    for result in rdr.records() {
        let record = result?;
        let mut family_vec_strings: Vec<String> = Vec::new();
        for name in record.iter() {
            if !name.is_empty() {
                family_vec_strings.push(name.to_string());
            }
        }

        names.push(family_vec_strings);
    }
    Ok(names)
}

/// Read inputted JSON file
fn read_json(file_path: &Path) -> io::Result<Vec<Vec<String>>> {
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    let data: Names = serde_json::from_reader(reader)?;
    Ok(data.names)
}
