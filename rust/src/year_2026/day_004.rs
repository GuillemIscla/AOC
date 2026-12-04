use parse::*;

use crate::year_2026::day_004::barcode::Barcode;

mod barcode;
mod color;
mod parse;

#[allow(dead_code)]
pub fn part_1() {
    let barcodes = parse(None);
    let instructions: usize = barcodes.into_iter().map(|b| b.count_instructions()).sum();
    println!("Part 1: {}", instructions);
}

#[allow(dead_code)]
pub fn part_2() {
    let barcodes = parse(None);
    let mut barcode = Barcode::from_string("".to_string());
    barcodes.into_iter().for_each(|other| barcode.merge(other));
    let instructions: usize = barcode.count_instructions_fast();
    println!("Part 2: {}", instructions);
}
