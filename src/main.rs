#![allow(unused)]
mod day1;
mod day2;
mod day3;
mod day4;
mod day5;
mod day6;
mod day7;
mod day8;
mod day9;
mod day10;
mod day11;
mod day12;

use std::time::Instant;

use paste::paste;

macro_rules! day {
    ($day:tt) => {
        let now = Instant::now();
        if $day == 12 {
            println!(
                "┏━━━━━━━ DAY {:<2} ━━━━━━━┓\n┃{:<22}┃\n┃{:<22}┃",
                $day,
                paste! { [<day $day>]::part_one() },
                ""
            );
            println!("┃{:<22?}┃\n┗━━━━━━━━━━━━━━━━━━━━━━┛", now.elapsed());
        } else {
            println!(
                "┏━━━━ DAY {:<2} ━━━━┓\n┃{:<16}┃\n┃{:<16}┃\n┃{:16}┃",
                $day,
                paste! { [<day $day>]::part_one() },
                paste! { [<day $day>]::part_two() },
                ""
            );
            println!("┃{:<16?}┃\n┗━━━━━━━━━━━━━━━━┛\n", now.elapsed());
        }
    };
}

fn main() {
    let start = Instant::now();
    day!(1);
    day!(2);
    day!(3);
    day!(4);
    day!(5);
    day!(6);
    day!(7);
    day!(8);
    day!(9);
    day!(10);
    day!(11);
    day!(12);
    println!("all days took {:?}", start.elapsed());
}
