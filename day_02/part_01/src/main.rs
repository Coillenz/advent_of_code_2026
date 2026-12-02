use std::fs;

const SEQUENCE: [char; 6] =  ['r', 'o', 'y', 'g', 'b', 'v'];
const INPUT_PATH: &str = "input.txt";

fn main() {
    let program_buffer = fs::read_to_string(INPUT_PATH).unwrap();
    for program in program_buffer.lines() {
        println!("{:}", run_program(program));
    }
}

/// Runs the program
fn run_program(program: &str) -> usize {
    let mut curr_seq_pos: usize = 1;
    let mut steps_taken: usize = 0;
    for char in program.chars() {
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

            curr_seq_pos +=1;
        }
    }

    return steps_taken;
}