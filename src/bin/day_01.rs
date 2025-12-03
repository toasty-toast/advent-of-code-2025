use std::process;

mod utils;

pub fn main() {
    let input = parse_input();
    solve_part1(&input);
    solve_part2(&input);
}

fn parse_input() -> Vec<String> {
    return utils::read_puzzle_input();
}

fn solve_part1(input: &Vec<String>) {
    let mut current: i32 = 50;
    let mut num_zeroes: i32 = 0;
    input.iter().for_each(|line| {
        let direction = line.chars().next().unwrap();
        let count = line[1..line.len()].parse::<i32>().unwrap();
        match direction {
            'L' => current = (current - count) % 100,
            'R' => current = (current + count) % 100,
            _ => {
                eprintln!("Invalid direction {}", direction);
                process::exit(1);
            }
        }

        if current == 0 {
            num_zeroes += 1;
        }
    });

    println!("Part 1: {}", num_zeroes);
}

fn solve_part2(input: &Vec<String>) {
    let mut current: i32 = 50;
    let mut num_zeroes: i32 = 0;
    input.iter().for_each(|line| {
        let direction = line.chars().next().unwrap();
        let count = line[1..line.len()].parse::<i32>().unwrap();
        match direction {
            'L' => {
                for _ in 0..count {
                    current = (current - 1) % 100;
                    if current == 0 {
                        num_zeroes += 1;
                    }
                }
            }
            'R' => {
                for _ in 0..count {
                    current = (current + 1) % 100;
                    if current == 0 {
                        num_zeroes += 1;
                    }
                }
            }
            _ => {
                eprintln!("Invalid direction {}", direction);
                process::exit(1);
            }
        }
    });

    println!("Part 1: {}", num_zeroes);
}
