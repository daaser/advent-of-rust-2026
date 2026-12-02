use itertools::Itertools;

#[cfg(not(debug_assertions))]
const INPUT: &str = include_str!("input.txt");
#[cfg(debug_assertions)]
const INPUT: &str = r#"roygbvroygbvroygbv"#;

fn distance(input: &str) -> usize {
    let mut idx = 0;
    let mut distance = 0;
    let space = ['r', 'o', 'y', 'g', 'b', 'v'];
    let space_len = space.len();
    for c in input.trim().chars() {
        let mut moved = 0;
        while space[(idx + 1) % space_len] != c {
            moved += 1;
            idx += 1;
        }
        distance += moved + 1;
        idx += 1;
    }
    distance
}

pub fn part_one() -> usize {
    distance(INPUT.trim())
}

pub fn part_two() -> usize {
    distance(
        INPUT
            .trim()
            .chars()
            .sorted_unstable_by(|&a, &b| rank(b).cmp(&rank(a)))
            .collect::<String>()
            .as_ref(),
    )
}

fn rank(c: char) -> usize {
    match c {
        'r' => 2 << 6,
        'v' => 2 << 5,
        'b' => 2 << 4,
        'g' => 2 << 3,
        'y' => 2 << 2,
        'o' => 2 << 1,
        _ => 0,
    }
}
