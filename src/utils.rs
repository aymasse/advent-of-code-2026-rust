use std::env;
use std::io::{self, BufRead};
use std::fs::File;
use std::num::ParseIntError;
use std::path::Path;

// The output is wrapped in a Result to allow matching on errors.
// Returns an Iterator to the Reader of the lines of the file.
pub fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

fn get_args() -> Vec<String> {
    env::args().collect()
}

fn get_arg(arg_number: usize) -> String {
    let args: Vec<String> = get_args();

    args[arg_number].clone()
}

pub fn get_day_number() -> Result<usize, ParseIntError> {
    get_arg(1).parse()
}

pub fn get_input_path() -> String {
    get_arg(2)
}