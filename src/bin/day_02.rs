mod utils;

use regex::Regex;

#[derive(Debug)]
struct Range {
    start: u64,
    end: u64,
}

pub fn main() {
    let ranges = parse_input();
    solve_part1(&ranges);
    solve_part2(&ranges);
}

fn parse_input() -> Vec<Range> {
    let input = utils::read_puzzle_input().first().unwrap().to_string();
    let range_regex = Regex::new(r"^(\d+)\-(\d+)$").unwrap();
    return input
        .split(',')
        .into_iter()
        .map(|range_str| {
            let Some(captures) = range_regex.captures(range_str) else {
                panic!("Range did not match regex");
            };

            let start = captures[1].parse::<u64>().unwrap();
            let end = captures[2].parse::<u64>().unwrap();

            return Range {
                start: start,
                end: end,
            };
        })
        .collect();
}

fn solve_part1(ranges: &Vec<Range>) {
    let result = ranges
        .iter()
        .flat_map(|range| (range.start..range.end + 1).collect::<Vec<u64>>())
        .map(|value| value.to_string())
        .filter(|value| value.len() % 2 == 0)
        .filter(|value| {
            let (first, second) = value.split_at(value.len() / 2);
            return first == second;
        })
        .map(|value| value.parse::<u64>().unwrap())
        .sum::<u64>();
    println!("Part 1: {}", result);
}

fn solve_part2(ranges: &Vec<Range>) {
    let result = ranges
        .iter()
        .flat_map(|range| (range.start..range.end + 1).collect::<Vec<u64>>())
        .map(|value| value.to_string())
        .filter(|value| {
            return (1..(value.len() / 2) + 1)
                .into_iter()
                .filter(|length| value.len() % length == 0)
                .any(|length| {
                    let repeats = value.len() / length;
                    let sub_str = &value[..length];
                    let test_str = sub_str.repeat(repeats);
                    return test_str == *value;
                });
        })
        .map(|value| value.parse::<u64>().unwrap())
        .sum::<u64>();
    println!("Part 2: {}", result);
}
