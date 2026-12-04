use itertools::Itertools;

#[cfg(not(debug_assertions))]
const INPUT: &str = include_str!("input.txt");
#[cfg(debug_assertions)]
const INPUT: &str = r#"rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r"#;

fn count(input: &str) -> usize {
    let mut total = 0;
    for line in input.lines().map(|line| line.chars().collect_vec()) {
        'outer: for l in 1.. {
            for i in 0..l {
                if !line
                    .iter()
                    .skip(i)
                    .step_by(l)
                    .filter(|c| char::ne(c, &'?'))
                    .all_equal()
                {
                    continue 'outer;
                }
            }
            total += l;
            break;
        }
    }
    total
}

pub fn part_one() -> usize {
    count(INPUT.trim())
}

pub fn part_two() -> usize {
    count(&INPUT.trim().replace("\n", ""))
}
