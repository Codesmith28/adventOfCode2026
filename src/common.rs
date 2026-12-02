use std::fs::read_to_string;

/// Reads the raw input file for the given day from `src/input/d{day}.txt`.
pub fn read_file(day: u8) -> Result<String, String> {
    let path = format!("src/input/d{day}.txt");
    read_to_string(&path).map_err(|e| format!("Failed to read {path}: {e}"))
}

/// Reads the input file for the given day and splits it into lines.
pub fn read_input(day: u8) -> Result<Vec<String>, String> {
    Ok(read_file(day)?.lines().map(String::from).collect())
}
