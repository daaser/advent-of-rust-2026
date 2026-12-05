use std::collections::{HashSet, VecDeque};
use std::iter::repeat_n;
use std::str::FromStr;

use itertools::Itertools;

#[cfg(not(debug_assertions))]
const INPUT: &str = include_str!("input.txt");
#[cfg(debug_assertions)]
const INPUT: &str = r#"[9] [*9] [/2] [1->9] [oct] [bksp]"#;

#[derive(Debug, Clone)]
enum Action {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace(char, char),
    Octal,
    Bksp,
}

fn to_digit(c: char) -> Result<i64, ()> {
    if !c.is_alphanumeric() {
        return Err(());
    }
    c.to_digit(10).map(i64::from).ok_or_else(|| ())
}

impl FromStr for Action {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.chars().collect_vec().as_slice() {
            &['[', opt, ']'] => Ok(Action::Append(to_digit(opt)?)),
            &['[', '*', opt, ']'] => Ok(Action::Multiply(to_digit(opt)?)),
            &['[', '/', opt, ']'] => to_digit(opt).map(|d| Action::Divide(d as i64)),
            &['[', from, '-', '>', to, ']'] => Ok(Action::Replace(from, to)),
            &['[', 'o', 'c', 't', ']'] => Ok(Action::Octal),
            &['[', 'b', 'k', 's', 'p', ']'] => Ok(Action::Bksp),
            _ => Err(()),
        }
    }
}

fn eval(actions: &[Action], limit: bool) -> i64 {
    let mut val = 0i64;
    for action in actions {
        let rewindable = val;
        val = match action {
            Action::Append(x) => {
                if val == 0 {
                    *x
                } else {
                    format!("{val}{x}").parse().unwrap()
                }
            }
            Action::Multiply(x) => val * *x,
            Action::Divide(x) => val / *x,
            Action::Replace(x, y) => val.to_string().replace(*x, &y.to_string()).parse().unwrap(),
            Action::Octal => format!("{val:o}").parse().unwrap(),
            Action::Bksp => val / 10,
        };
        if limit && val.checked_ilog10().unwrap_or(0) + 1 > 4 {
            val = rewindable;
        }
    }
    val
}

pub fn part_one() -> i64 {
    let actions = INPUT
        .split_ascii_whitespace()
        .map(Action::from_str)
        .map(Result::unwrap)
        .collect_vec();
    let mut seen = HashSet::new();
    for k in 1..=3 {
        for seq in repeat_n(actions.clone().into_iter(), k).multi_cartesian_product() {
            seen.insert(eval(&seq, false));
        }
    }
    seen.iter().sum()
}

pub fn part_two() -> i64 {
    let actions = INPUT
        .split_ascii_whitespace()
        .map(Action::from_str)
        .map(Result::unwrap)
        .collect_vec();
    let mut seen = HashSet::new();
    let mut queue = VecDeque::from([Vec::<Action>::new()]);
    while let Some(seq) = queue.pop_front() {
        for action in actions.iter() {
            let mut s = seq.clone();
            s.push(action.clone());
            if seen.insert(eval(&s, true)) {
                queue.push_back(s);
            }
        }
    }
    seen.iter().sum()
}
