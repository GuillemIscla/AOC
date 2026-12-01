use itertools::Itertools;
use parse::*;

mod parse;

#[allow(dead_code)]
pub fn part_1() {
    let input = parse(false);

    let mut vec = input
        .iter()
        .map(|i| (input.iter().filter(|j| **j == *i).count(), *i))
        .collect::<Vec<(usize, i32)>>();

    vec.sort_by(|(a, _), (b, _)| b.cmp(a));

    let mut vec2: Vec<i32> = vec.iter().map(|(_, i)| *i).unique().collect::<Vec<i32>>();

    vec2.drain(3..);

    let result = vec2.iter().product::<i32>();

    println!("Part 1: {}", result);
}

#[allow(dead_code)]
pub fn part_2() {
    let input = parse(false);

    let mut vec = input
        .iter()
        .map(|i| (input.iter().filter(|j| **j == *i).count(), *i))
        .collect::<Vec<(usize, i32)>>();

    vec.sort_by(|(a, _), (b, _)| a.cmp(b));

    let mut vec2: Vec<i32> = vec.iter().map(|(_, i)| *i).unique().collect::<Vec<i32>>();

    vec2.drain(3..);

    let result = vec2.iter().product::<i32>();

    println!("Part 2: {}", result);
}
