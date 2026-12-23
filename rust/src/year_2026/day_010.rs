use parse::*;

mod lake_region;
mod parse;

#[allow(dead_code)]
pub fn part_1() {
    let lake_regions = parse(None);

    let instructions: usize = lake_regions
        .into_iter()
        .map(|lake_region| lake_region.instructions_count_to_shelters())
        .product();

    println!("Part 1: {}", instructions);
}

#[allow(dead_code)]
pub fn part_2() {
    let lake_regions = parse(None);

    let instructions: usize = lake_regions
        .into_iter()
        .map(|lake_region| lake_region.broadcast_instructions_count_to_shelters())
        .product();

    println!("Part 2: {}", instructions);
}
