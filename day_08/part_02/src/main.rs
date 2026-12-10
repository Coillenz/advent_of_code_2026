use std::fs;

struct PasswordRequirements {
    seed: String,
    start_pos: usize,
    length: usize,
}

const OFFSET: usize = 100000000000000;

fn main() {
    let requirements = parse_input("input.txt");
    let password = calculate_password(requirements);
    println!("Password: {}", password);
    println!("Is valid: {}", "vvbgdvckbqrdkvcq" == password);
}

/// Calculates the password
fn calculate_password(requirements: PasswordRequirements) -> String {
    let last_pwd_idx = (requirements.start_pos - 1) + requirements.length;

    let mut required_steps = 1;
    let mut step_end_idx = requirements.seed.len();
    while step_end_idx < last_pwd_idx {
        required_steps += 1;
        step_end_idx += required_steps;
    }

    let buffer_step_end_pos = required_steps + (required_steps - 1);
    let password_source_buffer = generate_buffer(&requirements, buffer_step_end_pos - 1);
    println!(
        "Buffer: {:?}",
        password_source_buffer
            .clone()
            .into_iter()
            .collect::<String>()
    );

    let pwd_start_idx = requirements.start_pos - 1;
    let final_step_start_idx = step_end_idx - required_steps;
    let password_step_offset = get_offset(
        pwd_start_idx,
        requirements.length,
        final_step_start_idx,
        step_end_idx,
        required_steps,
    );
    let mut step_idx = buffer_step_end_pos - password_step_offset;
    let mut steps_passed = 0;
    let mut password = Vec::<char>::new();
    while password.len() < requirements.length {
        password.push(password_source_buffer[step_idx]);

        step_idx -= 1;
        let start_of_step_idx = buffer_step_end_pos - required_steps - 1;
        if step_idx < start_of_step_idx {
            steps_passed += 1;
            step_idx += (required_steps - steps_passed + 1) + 1;
        }
    }

    return password.into_iter().collect();
}

/// Gets the offset in the buffer for the password start and steps
fn get_offset(
    password_start_idx: usize,
    password_length: usize,
    final_step_start_idx: usize,
    final_step_end_idx: usize,
    step_length: usize,
) -> usize {
    if password_start_idx >= final_step_start_idx {
        return password_start_idx - (final_step_end_idx - step_length);
    }

    let password_end_idx = password_start_idx + password_length;
    let length_left = (password_end_idx + 1) - (final_step_start_idx + 1);
    return step_length - (password_length - length_left) + 1;
}

/// Generates the buffer
fn generate_buffer(requirements: &PasswordRequirements, step_end_idx: usize) -> Vec<char> {
    let mut step = 1;
    let mut password_source_buffer = Vec::from(requirements.seed.chars().collect::<Vec<char>>());
    while password_source_buffer.len() <= step_end_idx {
        let step_end_idx = step + step - 1;

        for i in 0..step {
            let character = password_source_buffer[step_end_idx - 1 - i];
            password_source_buffer.push(character);
        }

        step += 1;
    }

    return password_source_buffer;
}

/// Parses the input into requirements
fn parse_input(path: &str) -> PasswordRequirements {
    let input = fs::read_to_string(path).unwrap();
    let lines = input.lines().collect::<Vec<_>>();
    let seed_line = lines[0].to_string();
    let start_line = lines[1].to_string();
    let length_line = lines[2].to_string();

    // Parse the input
    let raw_seed = seed_line.strip_prefix("Seed: ").unwrap().to_string();
    let raw_start_pos = start_line
        .strip_prefix("Password start: ")
        .unwrap()
        .to_string();
    let raw_length = length_line
        .strip_prefix("Password length: ")
        .unwrap()
        .to_string();

    return PasswordRequirements {
        seed: raw_seed,
        start_pos: raw_start_pos.parse::<usize>().unwrap() + OFFSET,
        length: raw_length.parse().unwrap(),
    };
}
