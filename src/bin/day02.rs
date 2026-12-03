use std::collections::HashMap;
use std::iter::{Cycle, Enumerate, TakeWhile};
use std::str::Chars;
use std::thread::current;
use advent_of_code_2026::lib::DataSource;

fn main() {
    let top_three_multiplied = part1();
    println!("{:?}", top_three_multiplied);

    let least_three_multiplied = part2();
    println!("{:?}", least_three_multiplied);
}

fn part1() -> u32 {
    let program = DataSource::Input(2).read_to_string().unwrap();
    let mut current_index = 0;
    let mut distance = 0;
    for c in program.chars() {
        let mut waypoints = "roygbv"
            .chars()
            .into_iter()
            .cycle()
            .enumerate()
            .skip(current_index + 1);
        if let Some((next_index, _)) = waypoints.find(|&(_, x)| c == x) {
            distance += next_index - current_index;
            current_index = next_index
        }
    }
    distance as u32
}

fn part2() -> u32 {
    0
}
