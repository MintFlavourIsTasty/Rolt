use std::fs::File;
use std::io::{self, BufRead, BufReader};

pub fn lexer(x: &str) -> io::Result<()> {
    let file = File::open(x)?;
    let reader = BufReader::new(file);

    for line in reader.lines() {
        println!("{}", line?);
    }
    Ok(())
}