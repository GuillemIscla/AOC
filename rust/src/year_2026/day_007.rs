use std::collections::HashMap;

use parse::*;

use crate::year_2026::day_007::shovel_direction::ShovelDirection;

mod parse;
mod shovel_direction;

#[allow(dead_code)]
pub fn part_1() {
    let shovel_directions = parse(None);

    let mut places: HashMap<String, (i32, i32)> = HashMap::new();

    let place = ShovelDirection::find_place("SHOVEL".to_owned(), &shovel_directions, &mut places);

    println!("Part 1: {},{}", place.0, place.1);
}

#[allow(dead_code)]
pub fn part_2() {
    let mut shovel_directions = parse(None);

    let new_directions_1 = ShovelDirection::add_two_betweens(&shovel_directions);
    let new_directions_2 = ShovelDirection::add_magic_four(&shovel_directions);

    shovel_directions.extend(new_directions_1);
    shovel_directions.extend(new_directions_2);

    let cache = ShovelDirection::train_cache(&shovel_directions);

    let what = "X";

    let place = *cache.get(what).expect("Cannot find the required data");

    println!("Part 2: {},{}", place.0, place.1);
}
