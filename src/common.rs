use std::fs::read_to_string;

fn read_file(day: u8) -> String {
    let path = format!("src/input/d{day}.txt");
    read_to_string(&path).unwrap_or_else(|e| panic!("Failed to read {path}: {e}"))
}

pub fn read_input(day: u8) -> Vec<String> {
    read_file(day).lines().map(String::from).collect()
}
