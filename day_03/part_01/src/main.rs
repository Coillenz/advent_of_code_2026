use std::fs;

const INPUT: &str = "input.txt";

#[derive(Debug, PartialEq, Clone)]
struct Point {
    x: usize,
    y: usize,
}

#[derive(Debug, PartialEq, Clone)]
struct Square {
    top_left: Point,
    bottom_left: Point,
    bottom_right: Point,
    top_right: Point,
}

fn main() {
    println!("{}", find_squares(parse_input(INPUT)));
}

/// Finds squares in the passed grid
fn find_squares(grid: Vec<Vec<bool>>) -> usize {
    let mut squares = 0;

    for (x, row) in grid.iter().enumerate() {
        for (y, is_tree) in row.iter().enumerate() {
            if !is_tree {
                continue;
            }

            let result = check_squares(&grid, x, y);
            for square in result {
                println!("Found square: {:?}", square);
                squares += 1;
            }
        }
    }

    return squares;
}

/// Traverses a square in the grid
fn check_squares(grid: &Vec<Vec<bool>>, x: usize, y: usize) -> Vec<Square> {
    let squares = Vec::<Square>::new();
    let start_pos = Point { x: x, y: y };
    let curr_pos = Point {x: x, y: y + 1};
    return check_bottom_left(grid, squares, start_pos, curr_pos);
}

/// Checks for the bottom left of the square
fn check_bottom_left(grid: &Vec<Vec<bool>>, mut squares: Vec<Square>, start_pos: Point, mut curr_pos: Point) -> Vec<Square> {
    if curr_pos.y >= grid[curr_pos.x].len() {
        return squares;
    }

    if !grid[curr_pos.x][curr_pos.y] {
        curr_pos.y += 1;
        return check_bottom_left(grid,  squares, start_pos, curr_pos);
    }

    // Current square
    let square = Square {
        top_left: start_pos.clone(),
        bottom_left: curr_pos.clone(),
        bottom_right: Point { x: 0, y: 0 },
        top_right: Point { x: 0, y: 0 }
    };

    let result = check_bottom_right(grid, square);
    if result.is_some() {
        squares.push(result.unwrap());
    }

    curr_pos.y += 1;
    return check_bottom_left(grid, squares, start_pos, curr_pos);
}

/// Checks for the bottom right of the square
fn check_bottom_right(grid: &Vec<Vec<bool>>, mut square: Square) -> Option<Square> {
    let side_length = square.bottom_left.y - square.top_left.y;
    let x = square.bottom_left.x + side_length;
    let y = square.bottom_left.y;

    if x >= grid.len() {
        return None;
    }

    if grid[x][y] {
        square.bottom_right = Point { x: x, y: y };
        return check_top_right(grid, square);
    }

    return None;
}

/// Checks the top right of the square
fn check_top_right(grid: &Vec<Vec<bool>>, mut square: Square) -> Option<Square> {
    let x = square.bottom_right.x;
    let y = square.top_left.y;

    if grid[x][y] {
        square.top_right = Point {x: x, y: square.top_left.y};
        return Some(square);
    }

    return None;
}

/// Parses the input
fn parse_input(path: &str) -> Vec<Vec<bool>> {
    let input = fs::read_to_string(path).unwrap();
    let mut grid = Vec::<Vec<bool>>::new();
    for line in input.lines() {
        let mut row = Vec::<bool>::new();
        for character in line.chars() {
            row.push(character == '#');
        }

        grid.push(row);
    }

    return grid;
}
