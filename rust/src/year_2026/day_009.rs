use parse::*;

mod mainboard;
mod parse;

#[allow(dead_code)]
pub fn part_1() {
    let mut mainboard = parse(None);

    mainboard.fix_damaged();

    println!("Part 1: {}", mainboard.print_cost());
}

#[allow(dead_code)]
pub fn part_2() {
    let mut mainboard = parse(None);

    mainboard.fix_damaged();

    let fixed_mainboard = mainboard
        .fix_into_single_circuit()
        .expect("Could not fix the mainboard into a single circuit");

    println!("Part 2: {}", fixed_mainboard.print_cost());
}
