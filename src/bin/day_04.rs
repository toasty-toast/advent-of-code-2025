mod utils;

type Grid = Vec<Vec<PositionType>>;

#[derive(Debug, PartialEq, Eq, Clone)]
enum PositionType {
    Empty,
    Paper,
}

pub fn main() {
    let grid = parse_input();
    solve_part1(&grid);
    solve_part2(&grid);
}

fn parse_input() -> Grid {
    return utils::read_puzzle_input()
        .iter()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '.' => PositionType::Empty,
                    '@' => PositionType::Paper,
                    _ => panic!("Unrecognized input character"),
                })
                .collect()
        })
        .collect();
}

fn solve_part1(grid: &Grid) {
    let mut count = 0;
    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if grid[i][j] == PositionType::Paper && count_adjacent_paper(&grid, i, j) < 4 {
                count += 1;
            }
        }
    }
    println!("Part 1: {}", count);
}

fn solve_part2(grid: &Grid) {
    let mut working_grid = grid.clone();
    let mut removed_count = 0;
    loop {
        let mut grid_copy = working_grid.clone();
        let mut modified = false;

        for i in 0..grid.len() {
            for j in 0..grid[i].len() {
                if working_grid[i][j] == PositionType::Paper
                    && count_adjacent_paper(&working_grid, i, j) < 4
                {
                    grid_copy[i][j] = PositionType::Empty;
                    modified = true;
                    removed_count += 1;
                }
            }
        }

        if !modified {
            break;
        }

        working_grid = grid_copy;
    }

    println!("Part 2: {}", removed_count);
}

fn count_adjacent_paper(grid: &Grid, row: usize, col: usize) -> i32 {
    let mut count = 0;

    // Position above and to the left
    if row > 0 && col > 0 && grid[row - 1][col - 1] == PositionType::Paper {
        count += 1;
    }

    // Position above
    if row > 0 && grid[row - 1][col] == PositionType::Paper {
        count += 1;
    }

    // Position above and to the right
    if row > 0 && col < grid[row].len() - 1 && grid[row - 1][col + 1] == PositionType::Paper {
        count += 1;
    }

    // Position to the left
    if col > 0 && grid[row][col - 1] == PositionType::Paper {
        count += 1;
    }

    // Position to the right
    if col < grid[row].len() - 1 && grid[row][col + 1] == PositionType::Paper {
        count += 1;
    }

    // Position below and to the left
    if row < grid.len() - 1 && col > 0 && grid[row + 1][col - 1] == PositionType::Paper {
        count += 1;
    }

    // Position below
    if row < grid.len() - 1 && grid[row + 1][col] == PositionType::Paper {
        count += 1;
    }

    // Position below and to the right
    if row < grid.len() - 1
        && col < grid[row].len() - 1
        && grid[row + 1][col + 1] == PositionType::Paper
    {
        count += 1;
    }

    return count;
}
