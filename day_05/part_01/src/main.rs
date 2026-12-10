use std::{collections::HashSet, fs};

use crate::Instruction::{ADD, BACKSPACE, DIVIDE, MULTIPLY, OCTAL, REPLACE};

#[derive(Debug)]
enum Instruction {
    ADD(u32),
    MULTIPLY(u32),
    DIVIDE(u32),
    REPLACE(u32, u32),
    OCTAL,
    BACKSPACE,
}

fn main() {
    let input = parse_input("example.txt");
    let result = HashSet::<u32>::new();
    println!("{:?}", input);
}

/// Finds all reachable numbers
fn get_reachable_numbers(
    instructions: Vec<Instruction>,
    curr_amount: u32,
    curr_instructions: HashSet<u32>,
    numbers: &mut HashSet<u32>,
    left: usize,
) {
    if left == 0 {
        return;
    }

    for instruction in instructions {
        match instruction {
            ADD(amount) => {
                let new_amount = 
            }
            MULTIPLY(amount) => {

            }
            DIVIDE(amount) => {

            }
            REPLACE(a, b) => {
                
            }
        }
    }
}

fn parse_input(path: &str) -> Vec<Instruction> {
    let mut instructions = Vec::<Instruction>::new();
    let input = fs::read_to_string(path).unwrap();
    for instruction in input.trim().split(' ') {
        let raw_instruction = instruction.strip_circumfix("[", "]").unwrap();

        println!("Raw instruction: {:?}", raw_instruction);
        if raw_instruction.starts_with("*") {
            instructions.push(MULTIPLY(raw_instruction[1..].parse().unwrap()));
            continue;
        }

        if raw_instruction.starts_with("/") {
            instructions.push(DIVIDE(raw_instruction[1..].parse().unwrap()));
            continue;
        }

        let arrow_result = raw_instruction.find("->");
        if arrow_result.is_some() {
            let arrow_position = arrow_result.unwrap();
            let a = raw_instruction[..arrow_position].parse().unwrap();
            let b = raw_instruction[arrow_position + 2..].parse().unwrap();
            instructions.push(REPLACE(a, b));
            continue;
        }

        if raw_instruction == "oct" {
            instructions.push(OCTAL);
            continue;
        }

        if raw_instruction == "bksp" {
            instructions.push(BACKSPACE);
            continue;
        }

        instructions.push(ADD(raw_instruction.parse().unwrap()));
    }

    return instructions;
}
