use parse::*;

mod forest;
mod parse;

#[allow(dead_code)]
pub fn part_1() {
    let forest = parse(None);
    let squares = forest.count_squares();
    println!("Part 1: {}", squares);
}

#[allow(dead_code)]
pub fn part_2() {
    let forest = parse(None);
    let squares = forest.count_squares_with_rotation();
    println!("Part 2: {}", squares);
}
