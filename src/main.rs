mod day01;
mod utils;

use crate::utils::get_day_number;

fn main() {
    println!("Advent of Code 2026");

    if let Ok(day_number) = get_day_number() {
        if day_number == 1 {
            day01::main();
        }
    }
}
