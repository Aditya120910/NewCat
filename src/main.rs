use std::fs::File;
use std::io::{self, Read};
use std::path::Path;
use std::env;

fn read_file(path: impl AsRef<Path>) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    Ok(contents)
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    for i in 1..args.len() {
        let text = read_file(<String as Clone>::clone(&args[i]));
        println!("{}", text?.trim_end());
    }
    Ok(())
}
