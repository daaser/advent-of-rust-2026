use itertools::Itertools;

#[cfg(not(debug_assertions))]
const INPUT: &str = include_str!("input.txt");
#[cfg(debug_assertions)]
const INPUT: &str = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"#;

fn chunked_input() -> Vec<Vec<usize>> {
    let input = INPUT
        .lines()
        .filter(|line| !line.is_empty())
        .map(str::parse::<usize>)
        .map(Result::unwrap)
        .sorted()
        .collect_vec();
    input
        .chunk_by(|a, b| a == b)
        .map(ToOwned::to_owned)
        .sorted_by_key(|a| a.len())
        .collect_vec()
}

/// 294403265
pub fn part_one() -> usize {
    let input = chunked_input();
    assert!(input.len() >= 3);
    input.iter().rev().take(3).fold(1, |acc, a| acc * a[0])
}

/// 27766011
pub fn part_two() -> usize {
    let input = chunked_input();
    assert!(input.len() >= 3);
    input.iter().take(3).fold(1, |acc, a| acc * a[0])
}
