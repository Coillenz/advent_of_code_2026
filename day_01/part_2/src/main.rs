use std::{collections::HashMap, fs, vec};

const INPUT: &str = "./input.txt";

fn main() {
    let mut ids: Vec<i32> = vec![];
    for line in fs::read_to_string(INPUT).unwrap().lines() {
        let value = line.parse::<i32>().unwrap();
        ids.push(value);
    }

    let mut map: HashMap<i32, usize> = HashMap::new();
    for id in ids {
        map.entry(id).and_modify(|count| *count += 1).or_insert(1);
    }

    let mut sorted_ids: Vec<_> = map.iter().collect();
    sorted_ids.sort_by(| a, b | a.1.cmp(b.1));
    
    let result: i32 = sorted_ids[0].0 * sorted_ids[1].0 * sorted_ids[2].0;
    println!("{}", result);
}
