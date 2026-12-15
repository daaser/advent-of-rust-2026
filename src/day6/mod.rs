#[cfg(not(debug_assertions))]
const INPUT: &str = include_str!("input.txt");
#[cfg(debug_assertions)]
const INPUT: &str = r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"#;

pub fn part_one() -> usize {
    // for (id, conns) in INPUT
    //     .trim()
    //     .lines()
    //     .map(|l| l.split_once('-'))
    //     .map(Option::unwrap)
    //     .map(|(id, conns)| (id, conns.split(',').collect_vec()))
    // {
    //     println!("{id} -> {conns:?}");
    // }
    0
}

pub fn part_two() -> usize {
    0
}
