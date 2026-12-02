use std::collections::HashMap;
use advent_of_code_2026::lib::DataSource;

fn main() {
    let top_three_multiplied = part1();
    println!("{:?}", top_three_multiplied);

    let least_three_multiplied = part2();
    println!("{:?}", least_three_multiplied);
}

fn part1() -> u32 {
    let mut contents = DataSource::Input(1).read_to_string().unwrap();
    let hash_map = counts_by_id(&mut contents);
    let mut sorted_entries: Vec<(&u32, &u32)> = hash_map.iter().collect();
    sorted_entries.sort_by(|a, b| b.1.cmp(a.1));
    let top_three = sorted_entries.iter().take(3).map(|entry| entry.0);
    let top_three_multiplied = top_three.fold(1, |a, b| a * b);
    top_three_multiplied
}

fn part2() -> u32 {
    let mut contents = DataSource::Input(1).read_to_string().unwrap();
    let hash_map = counts_by_id(&mut contents);
    let mut sorted_entries: Vec<(&u32, &u32)> = hash_map.iter().collect();
    sorted_entries.sort_by(|a, b| a.1.cmp(b.1));
    let least_three = sorted_entries.iter().take(3).map(|entry| entry.0);
    let least_three_multiplied: u32 = least_three.fold(1, |a, b| a * b);
    least_three_multiplied
}

fn counts_by_id(contents: &mut String) -> HashMap<u32, u32> {
    let mut hash_map: HashMap<u32, u32> = HashMap::new();
    contents
        .lines()
        .filter_map(|line| line.parse::<u32>().ok())
        .for_each(|id|
            match hash_map.get_mut(&id) {
                Some(v) => *v += 1,
                None => {
                    let _ = hash_map.insert(id, 1);
                }
            }
        );
    hash_map
}
