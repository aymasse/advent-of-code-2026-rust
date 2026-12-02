use crate::utils::{self, get_input_path};
use std::{collections::HashMap, time::Instant};

fn get_most_frequent_ids(ids: &Vec<(usize, usize)>, number_of_ids: usize) -> Vec<&(usize, usize)> {
    ids.iter().rev().take(number_of_ids).collect()
}

fn get_least_frequent_ids(ids: &Vec<(usize, usize)>, number_of_ids: usize) -> Vec<&(usize, usize)> {
    ids.iter().take(number_of_ids).collect()
}

pub fn main() {
    let now = Instant::now();

    println!("Day 01");

    let file_path = get_input_path();

    let mut ids: HashMap<usize, usize> = HashMap::new();

    if let Ok(lines) = utils::read_lines(file_path) {
        for line in lines.map_while(Result::ok) {
            if let Ok(id) = line.parse::<usize>() {
                ids.entry(id)
                    .and_modify(|id_total| *id_total += 1)
                    .or_insert(1);
            }
        }
    }

    let mut entries: Vec<(usize, usize)> = ids.into_iter().collect();

    entries.sort_by_key(|&(_key, value)| value);

    let most_frequent_ids: Vec<&(usize, usize)> = get_most_frequent_ids(&entries, 3);
    println!("Most frequent ids:  {:?}", most_frequent_ids);
    let product: usize = most_frequent_ids.iter().map(|(key, _value)| key).product();
    println!("Most frequent product: {}", product);

    let least_frequent_ids: Vec<&(usize, usize)> = get_least_frequent_ids(&entries, 3);
    println!("Least frequent ids:  {:?}", least_frequent_ids);
    let product: usize = least_frequent_ids.iter().map(|(key, _value)| key).product();
    println!("Least frequent product: {}", product);

    println!("{}us", now.elapsed().as_micros());
}
