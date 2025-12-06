use itertools::Itertools;

mod utils;

#[derive(Debug)]
struct Bank {
    batteries: Vec<u32>,
}

pub fn main() {
    let banks = parse_input();
    solve_part1(&banks);
    solve_part2(&banks);
}

fn parse_input() -> Vec<Bank> {
    return utils::read_puzzle_input()
        .iter()
        .map(|line| Bank {
            batteries: line.chars().map(|c| c.to_digit(10).unwrap()).collect(),
        })
        .collect();
}

fn solve_part1(banks: &Vec<Bank>) {
    let result = banks
        .iter()
        .map(|bank| find_max_joltage(&bank, 2))
        .sum::<u64>();
    println!("Part 1: {}", result);
}

fn solve_part2(banks: &Vec<Bank>) {
    let result = banks
        .iter()
        .map(|bank| find_max_joltage(&bank, 12))
        .sum::<u64>();
    println!("Part 2: {}", result);
}

fn find_max_joltage(bank: &Bank, num_batteries: usize) -> u64 {
    let mut index = 0;
    let mut values = Vec::new();
    (0..num_batteries).rev().for_each(|i| {
        let remaining_batteries = &bank.batteries[index..bank.batteries.len() - i];

        let mut max_index = 0;
        let mut max_battery = 0;
        for j in 0..remaining_batteries.len() {
            let battery = remaining_batteries[j];
            if battery > max_battery {
                max_index = j;
                max_battery = battery;
            }
        }

        values.push(remaining_batteries[max_index]);
        index += max_index + 1;
    });

    return Itertools::join(&mut values.iter(), "")
        .parse::<u64>()
        .unwrap();
}
