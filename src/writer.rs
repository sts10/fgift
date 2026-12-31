use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

/// Open the output once. Return `None` if the user declines to overwrite a file.
pub fn create_destination(output: Option<&str>) -> io::Result<Option<Box<dyn Write>>> {
    let Some(path) = output else {
        return Ok(Some(Box::new(io::stdout().lock())));
    };

    let file = match File::create_new(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists && Path::new(path).is_file() => {
            eprintln!("File {path:?} already exists. Would you like to overwrite? (y/N)");
            let mut answer = String::new();
            io::stdin().read_line(&mut answer)?;
            if answer.trim_end_matches(['\r', '\n']) != "y" {
                return Ok(None);
            }
            File::create(path)?
        }
        Err(error) => return Err(error),
    };
    Ok(Some(Box::new(file)))
}
