use std::cmp::Ordering;
use std::collections::hash_map::Entry;
use std::collections::{HashMap, VecDeque};

use itertools::Itertools;

#[cfg(not(debug_assertions))]
const INPUT: &str = include_str!("input.txt");
#[cfg(debug_assertions)]
const INPUT: &str = r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd)]
enum Rule<'a> {
    At(&'a str, isize, isize),
    Offset(&'a str, isize, isize, &'a str),
    Between(&'a str, &'a str, &'a str),
}

// impl PartialOrd for Rule<'_> {
//     fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
//         match (self, other) {
//             (Rule::At(_, _), Rule::At(_, _)) => Some(Ordering::Equal),
//             (Rule::At(_, _), Rule::Offset(_, _, _)) => Some(Ordering::Greater),
//             (Rule::At(_, _), Rule::Between(_, _)) => Some(Ordering::Greater),
//             (Rule::Offset(_, _, _), Rule::At(_, _)) => Some(Ordering::Less),
//             (Rule::Offset(_, _, _), Rule::Offset(_, _, _)) => Some(Ordering::Equal),
//             (Rule::Offset(_, _, _), Rule::Between(_, _)) => Some(Ordering::Greater),
//             (Rule::Between(_, _), Rule::At(_, _)) => Some(Ordering::Greater),
//             (Rule::Between(_, _), Rule::Offset(_, _, _)) => Some(Ordering::Less),
//             (Rule::Between(_, _), Rule::Between(_, _)) => Some(Ordering::Equal),
//         }
//     }
// }

fn parse_coords(coords: &str) -> (isize, isize) {
    coords
        .split_once(',')
        .map(|(x, y)| (x.parse().unwrap(), y.parse().unwrap()))
        .unwrap()
}

fn build_rules<'a>(input: &'a str) -> (&'a str, HashMap<&'a str, Rule<'a>>) {
    let mut rules = HashMap::new();
    for line in input.trim().lines() {
        let (name, rest) = line.split_once(" is ").unwrap();
        match rest {
            rest if rest.contains("at") => {
                let (_, coords) = rest.split_once("at ").unwrap();
                let (x, y) = parse_coords(coords);
                rules.insert(name, Rule::At(name, x, y));
            }
            rest if rest.contains("from") => {
                let (coords, from) = rest.split_once(" from ").unwrap();
                let (x, y) = parse_coords(coords);
                rules.insert(name, Rule::Offset(name, x, y, from));
            }
            rest if rest.contains("between") => {
                let (_, and) = rest.split_once("between ").unwrap();
                let (a, b) = and.split_once(" and ").unwrap();
                rules.insert(name, Rule::Between(name, a, b));
            }
            _ => unreachable!(),
        }
    }
    (input, rules)
}

pub fn part_one() -> String {
    let (_, mut rules) = build_rules(INPUT);
    let shovel = *rules.get("SHOVEL").unwrap();

    let mut queue = VecDeque::new();
    queue.push_back(shovel);
    while let Some(rule) = queue.pop_front() {
        match rule {
            Rule::Offset(to, x, y, from) => {
                let from_rule = *rules.get(from).unwrap();
                let to_rule = *rules.get(to).unwrap();
                if let Rule::At(_, dx, dy) = from_rule {
                    let r = rules.entry(to).and_modify(|r| {
                        *r = Rule::At(to, x + dx, y + dy);
                    });
                } else {
                    queue.push_back(from_rule);
                    queue.push_back(rule);
                }
            }
            Rule::Between(name, a, b) => {
                let a_rule = *rules.get(a).unwrap();
                let b_rule = *rules.get(b).unwrap();
                if let Rule::At(_, x1, y1) = a_rule
                    && let Rule::At(_, x2, y2) = b_rule
                {
                    let r = rules.entry(name).and_modify(|r| {
                        *r = Rule::At(name, (x1 + x2) / 2, (y1 + y2) / 2);
                    });
                } else {
                    queue.push_back(a_rule);
                    queue.push_back(b_rule);
                    queue.push_back(rule);
                }
            }
            _at => {}
        }
    }
    let Some(Rule::At(_, x, y)) = rules.get("SHOVEL") else { unreachable!() };
    format!("{x},{y}")
}

pub fn part_two() -> usize {
    //     let (_, mut rules) = build_rules(
    //         r#"A is at 0,0
    // D is at 2,0
    // A is between B and C
    // D is between B and X
    // C is between D and X"#
    //             .trim(),
    //     );
    //     dbg!(&rules);
    //     let big_x = *rules.get("X").unwrap();
    //
    //     let mut queue = VecDeque::from_iter(rules.values().map(|r| *r));
    //     while let Some(rule) = queue.pop_front() {
    //         match rule {
    //             Rule::Offset(to, x, y, from) => {
    //                 let from_rule = rules.get(from).map(|r| *r);
    //                 let to_rule = rules.get(to).map(|r| *r);
    //                 if let Some(Rule::At(_, dx, dy)) = from_rule {
    //                     let r = rules.entry(to).and_modify(|r| {
    //                         *r = Rule::At(to, x + dx, y + dy);
    //                         println!(
    //                             "Rule that {to} is offset from {from} was finite. The new rule is \
    //                              {r:?}"
    //                         );
    //                     });
    //                 } else {
    //                     if let Some(from_rule) = from_rule {
    //                         println!(
    //                             "Rule that {to} is offset from {from} was not resolved. Pushing \
    //                              {from_rule:?} on the stack"
    //                         );
    //                         queue.push_back(from_rule);
    //                         // queue.push_back(rule);
    //                     };
    //                 }
    //             }
    //             Rule::Between(name, a, b) => {
    //                 let a_rule = rules.get(a).map(|r| *r);
    //                 let b_rule = rules.get(b).map(|r| *r);
    //                 if let Some(Rule::At(a_rule, x1, y1)) = a_rule
    //                     && let Some(Rule::At(b_rule, x2, y2)) = b_rule
    //                 {
    //                     let r = rules.entry(name).and_modify(|r| {
    //                         *r = Rule::At(name, (x1 + x2) / 2, (y1 + y2) / 2);
    //                         println!(
    //                             "Rule that {name} is between {a} and {b} resolved to finite values: \
    //                              {a_rule:?} and {b_rule:?}. The new rule is {r:?}."
    //                         );
    //                     });
    //                 } else {
    //                     println!(
    //                         "Rule that {name} is between {a} and {b} did not resolve to finite \
    //                          values: {a_rule:?} and {b_rule:?}"
    //                     );
    //                     if let Some(a_rule) = a_rule {
    //                         queue.push_back(a_rule)
    //                     };
    //                     if let Some(b_rule) = b_rule {
    //                         queue.push_back(b_rule)
    //                     };
    //                     // queue.push_back(rule);
    //                 }
    //             }
    //             _at => {}
    //         }
    //     }
    //     dbg!(&rules);
    //     let big_x = rules.get("X").expect("uh oh");
    //     println!("X is {big_x:?}");
    0
}
