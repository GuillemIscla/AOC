use std::collections::HashMap;

use parse::*;

mod parse;
mod room_schematic;

#[allow(dead_code)]
pub fn part_1() {
    let room_schematic = parse(None);

    let room_name = 'T';
    let level = 9;
    let mut cache: HashMap<(char, u32), room_schematic::RoomMap> = HashMap::new();

    let room_map = room_schematic.room_map(room_name, level, &mut cache);

    let result = room_map
        .paths
        .into_iter()
        .filter_map(|((a, b), distance)| {
            if a.1 == 0
                && b.1
                    == room_schematic
                        .get_room(room_name)
                        .room_size()
                        .pow(level + 1)
                        - 1
            {
                Some(distance)
            } else {
                None
            }
        })
        .min()
        .unwrap();

    println!("Part 1: {}", result);
}

#[allow(dead_code)]
pub fn part_2() {
    println!("Part 2: {}", "24*");
}
