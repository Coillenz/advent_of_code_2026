use std::{collections::HashMap, fs};

const SEQUENCE: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const INPUT_PATH: &str = "input.txt";

fn main() {
    let program_buffer = fs::read_to_string(INPUT_PATH).unwrap();
    for program in program_buffer.lines() {
        println!("Total steps: {:}", run_program(program));
    }
}

/// Runs the program
fn run_program(program: &str) -> usize {
    let optimized_program = rearrange_program(program);

    let mut curr_seq_pos: usize = 1;
    let mut steps_taken: usize = 0;
    for char in optimized_program.chars() {
        loop {
            // Record a step taken
            steps_taken += 1;

            // Return to the start of the sequence when the end is reached
            if curr_seq_pos == SEQUENCE.len() {
                curr_seq_pos = 0;
            }

            if char == SEQUENCE[curr_seq_pos] {
                curr_seq_pos += 1;
                break;
            }

            curr_seq_pos += 1;
        }
    }

    return steps_taken;
}

/// Rearranges the program according distance between points
/// It does so by sorting the items based on distance from one another
fn rearrange_program(program: &str) -> String {
    let waypoint_distances = calculate_waypoint_distances();
    let mut waypoint_count = count_waypoints_in_program(program);

    // Initialize with the first waypoint of the program
    let mut optimized_program = Vec::<char>::new();
    optimized_program.push('r');
    waypoint_count
        .entry(optimized_program[0])
        .and_modify(|value| *value -= 1);

    // Run until reaching the end of the program
    for idx in 0..program.len() {
        let source = optimized_program[idx];
        let distances = waypoint_distances.get(&source).unwrap();
        for (target, _) in distances {
            if !waypoint_count.contains_key(target) {
                continue;
            }
            
            if *waypoint_count.get(target).unwrap() == 0 {
                continue;
            }

            optimized_program.push(*target);
            waypoint_count.entry(*target).and_modify(| count | *count -= 1);
            break;
        }
    }
    
    return optimized_program.iter().collect();
}

/// Counts the occurrence of a waypoint in the program
fn count_waypoints_in_program(program: &str) -> HashMap<char, usize> {
    let mut waypoint_counts = HashMap::<char, usize>::new();
    for waypoint in program.chars() {
        waypoint_counts
            .entry(waypoint)
            .and_modify(|value| *value += 1)
            .or_insert(1);
    }

    return waypoint_counts;
}

/// Calculates the paypoint distances
fn calculate_waypoint_distances() -> HashMap<char, Vec<(char, usize)>> {
    let mut waypoint_distances = HashMap::<char, Vec<(char, usize)>>::new();
    for (source_pos, source) in SEQUENCE.iter().enumerate() {
        let mut target_distances = Vec::<(char, usize)>::new();
        for (target_pos, target) in SEQUENCE.iter().enumerate() {
            if target_pos == source_pos {
                target_distances.push((*target, SEQUENCE.len()));
                continue;
            }

            // Calculate the distances
            let seq_len = SEQUENCE.len();
            let distance = ((seq_len - (source_pos + 1)) + (target_pos + 1)) % seq_len;
            target_distances.push((*target, distance));
        }

        target_distances.sort_by(|a, b| b.1.cmp(&a.1));      
        waypoint_distances.insert(*source, target_distances);
    }

    return waypoint_distances;
}
