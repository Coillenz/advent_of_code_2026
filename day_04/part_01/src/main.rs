use std::fs;

const EXAMPLE: &str = "example.txt";
const INPUT: &str = "input.txt";

fn main() {
    let barcodes = parse_input(INPUT);
    
    let mut solution = 0;
    for barcode in barcodes {
        let result = optimize_barcode(barcode);
        solution += result.len();
    }

    println!("Solution: {}", solution);
}

fn optimize_barcode<'a>(barcode:  Vec<char>) -> String {
    let mut shortest_seq = Vec::<char>::new();
    for curr_ptr in 0..barcode.len() {
        shortest_seq.push(barcode[curr_ptr]);

        if check_repeating_sequence(&barcode, &shortest_seq) {
            return shortest_seq.into_iter().collect();
        }
    }

    return barcode.into_iter().collect();
}

/// Checks if the passed sequence is repeating in the barcode
fn check_repeating_sequence(barcode: &Vec<char>, sequence: &Vec<char>) -> bool {
    let mut local_sequence = sequence.clone();

    for barcode_ptr in local_sequence.len()..barcode.len() {
        let seq_ptr = barcode_ptr % local_sequence.len();
        if local_sequence[seq_ptr] == '?' {
            if barcode[barcode_ptr] != '?' {
                local_sequence[seq_ptr] = barcode[barcode_ptr];
            }

            continue;
        }

        if barcode[barcode_ptr] == '?' {
            continue;
        }

        if local_sequence[seq_ptr] != barcode[barcode_ptr] {
            return false;
        }
    }

    return true;
}

/// Parses the barcodes
fn parse_input(path: &str) -> Vec<Vec<char>> {
    let input = fs::read_to_string(path).unwrap();

    let mut barcodes = Vec::<Vec<char>>::new();
    for line in input.lines() {
        barcodes.push(line.chars().collect());
    }

    return barcodes;
}