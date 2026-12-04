use itertools::Itertools;

#[cfg(not(debug_assertions))]
const INPUT: &str = include_str!("input.txt");
#[cfg(debug_assertions)]
const INPUT: &str = r#"#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"#;

pub fn part_one() -> usize {
    let grid = INPUT
        .trim()
        .lines()
        .map(|line| line.chars().collect_vec())
        .collect_vec();
    let n = grid.len(); // we know the grid is square 😈
    let mut total = 0;
    for (y, row) in grid.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            for dx in (x + 1)..n {
                if cell == '#' && row.get(dx).is_some_and(|&x| x == '#') {
                    let dy = y + dx - x;
                    if let Some(new_row) = grid.get(dy)
                        && new_row[x] == '#'
                        && new_row[dx] == '#'
                    {
                        total += 1;
                    }
                }
            }
        }
    }
    total
}

pub fn part_two() -> usize {
    let grid = INPUT
        .trim()
        .lines()
        .map(|line| line.chars().collect_vec())
        .collect_vec();
    let n = grid.len() as isize; // we know the grid is square 😈
    let tree = |x: isize, y: isize| {
        x >= 0 && y >= 0 && x < n && y < n && grid[y as usize][x as usize] == '#'
    };

    let mut total = 0;
    for (y, row) in grid.iter().enumerate() {
        let y = y as isize;
        for x in 0..row.len() as isize {
            if !tree(x, y) {
                continue;
            }
            for a in 1isize..n {
                for b in 0isize..n {
                    if tree(x + a, y + b) && tree(x + a - b, y + b + a) && tree(x - b, y + a) {
                        total += 1;
                    }
                }
            }
        }
    }
    total
}
