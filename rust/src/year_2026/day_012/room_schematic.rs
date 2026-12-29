use std::{
    collections::HashMap,
    fmt,
    io::{self, ErrorKind},
    sync::LazyLock,
};

use itertools::Itertools;
use regex::Regex;

pub struct RoomSchematic {
    pub rooms: Vec<Room>,
}

pub struct Room {
    pub name: char,
    recursive: Vec<Vec<char>>,
    mundane: Vec<Vec<Tile>>,
}

#[derive(Debug, PartialEq)]
enum Tile {
    Wall,
    EmptySpace,
}

#[derive(Debug, Clone)]
pub struct RoomMap {
    pub entrances: Vec<(usize, usize)>,
    pub paths: HashMap<((usize, usize), (usize, usize)), usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct RecursiveCoordinate {
    i: usize,
    j: usize,
    inner_i: usize,
    inner_j: usize,
}

impl RecursiveCoordinate {
    fn to_regular(&self, room_size: usize, level: u32) -> (usize, usize) {
        (
            self.i * room_size.pow(level) + self.inner_i,
            self.j * room_size.pow(level) + self.inner_j,
        )
    }

    fn other_side(&self, room_size: usize, level: u32) -> Option<RecursiveCoordinate> {
        let sub_room_size = room_size.pow(level);
        if self.inner_i == 0 {
            self.i.checked_sub(1).map(|new_i| RecursiveCoordinate {
                i: new_i,
                j: self.j,
                inner_i: sub_room_size - 1,
                inner_j: self.inner_j,
            })
        } else if self.inner_i == sub_room_size - 1 {
            (self.i < room_size - 1).then_some(RecursiveCoordinate {
                i: self.i + 1,
                j: self.j,
                inner_i: 0,
                inner_j: self.inner_j,
            })
        } else if self.inner_j == 0 {
            self.j.checked_sub(1).map(|new_j| RecursiveCoordinate {
                i: self.i,
                j: new_j,
                inner_i: self.inner_i,
                inner_j: sub_room_size - 1,
            })
        } else if self.inner_j == sub_room_size - 1 {
            (self.j < room_size - 1).then_some(RecursiveCoordinate {
                i: self.i,
                j: self.j + 1,
                inner_i: self.inner_i,
                inner_j: 0,
            })
        } else {
            None
        }
    }
}

impl RoomSchematic {
    pub fn from_str(s: &str) -> io::Result<RoomSchematic> {
        let rooms = s
            .split("\n\n\n")
            .map(Room::from_str)
            .collect::<io::Result<Vec<Room>>>()?;
        Ok(RoomSchematic { rooms })
    }

    pub fn room_map(
        &self,
        room_name: char,
        level: u32,
        cache: &mut HashMap<(char, u32), RoomMap>,
    ) -> RoomMap {
        if let Some(cached_result) = cache.get(&(room_name, level)) {
            return cached_result.clone();
        }

        let result = if level == 0 {
            self.get_room(room_name).mundane_room_map()
        } else {
            let main_room = self.get_room(room_name);
            let entrances_expanded = self.get_entrances_for_main_room(main_room, level, cache);
            let room_size = main_room.recursive.len();

            let paths =
                entrances_expanded
                    .iter()
                    .fold(HashMap::new(), |mut acc, entrance_expanded| {
                        let new_paths = self
                            .get_paths_for_main_room(
                                entrance_expanded,
                                &entrances_expanded,
                                main_room,
                                level,
                                cache,
                            )
                            .into_iter()
                            .map(|((i, j), value)| {
                                (
                                    (
                                        i.to_regular(room_size, level),
                                        j.to_regular(room_size, level),
                                    ),
                                    value,
                                )
                            });
                        acc.extend(new_paths);
                        acc
                    });

            let entrances = entrances_expanded
                .into_iter()
                .filter_map(|recursive_coordinate| {
                    let regular_coordinate =
                        recursive_coordinate.to_regular(main_room.recursive.len(), level);
                    if paths
                        .keys()
                        .any(|(origin, _)| *origin == regular_coordinate)
                    {
                        Some(regular_coordinate)
                    } else {
                        None
                    }
                })
                .collect();

            RoomMap { entrances, paths }
        };
        cache.insert((room_name, level), result.clone());
        result
    }

    fn get_entrances_for_main_room(
        &self,
        main_room: &Room,
        level: u32,
        cache: &mut HashMap<(char, u32), RoomMap>,
    ) -> Vec<RecursiveCoordinate> {
        let mut entrances = Vec::new();
        let max = main_room.recursive.len() - 1;
        let inner_max = main_room.recursive.len().pow(level) - 1;
        for k in 0..main_room.recursive.len() {
            self.room_map(main_room.recursive[0][k], level - 1, cache)
                .entrances
                .into_iter()
                .for_each(|(inner_i, inner_j)| {
                    if inner_i == 0 {
                        entrances.push(RecursiveCoordinate {
                            i: 0,
                            j: k,
                            inner_i,
                            inner_j,
                        })
                    }
                });

            self.room_map(main_room.recursive[k][0], level - 1, cache)
                .entrances
                .into_iter()
                .for_each(|(inner_i, inner_j)| {
                    if inner_j == 0 {
                        entrances.push(RecursiveCoordinate {
                            i: k,
                            j: 0,
                            inner_i,
                            inner_j,
                        })
                    }
                });

            self.room_map(main_room.recursive[max][k], level - 1, cache)
                .entrances
                .into_iter()
                .for_each(|(inner_i, inner_j)| {
                    if inner_i == inner_max {
                        entrances.push(RecursiveCoordinate {
                            i: max,
                            j: k,
                            inner_i,
                            inner_j,
                        })
                    }
                });

            self.room_map(main_room.recursive[k][max], level - 1, cache)
                .entrances
                .into_iter()
                .for_each(|(inner_i, inner_j)| {
                    if inner_j == inner_max {
                        entrances.push(RecursiveCoordinate {
                            i: k,
                            j: max,
                            inner_i,
                            inner_j,
                        })
                    }
                });
        }
        entrances
    }

    fn get_paths_for_main_room(
        &self,
        origin: &RecursiveCoordinate,
        entrances_expanded: &Vec<RecursiveCoordinate>,
        main_room: &Room,
        level: u32,
        cache: &mut HashMap<(char, u32), RoomMap>,
    ) -> HashMap<(RecursiveCoordinate, RecursiveCoordinate), usize> {
        let mut to_visit: Vec<(RecursiveCoordinate, usize)> = vec![(origin.clone(), 0)];
        let mut visited = HashMap::new();

        while let Some((visiting, current_step)) = to_visit.pop() {
            let next_visitors =
                self.get_next_visitors_recursive(&visiting, main_room, level, cache);

            next_visitors
                .into_iter()
                .for_each(|(next_visitor, next_visitor_distance)| {
                    match to_visit
                        .iter()
                        .position(|(recursive_coordinate_in_vec, _)| {
                            *recursive_coordinate_in_vec == next_visitor
                        }) {
                        _ if visited
                            .iter()
                            .any(|(visited_node, _)| *visited_node == next_visitor) =>
                        {
                            ()
                        }
                        Some(index) if to_visit[index].1 > current_step + next_visitor_distance => {
                            to_visit.remove(index);
                            to_visit.push((next_visitor, next_visitor_distance))
                        }
                        Some(_) => (),
                        None => to_visit.push((next_visitor, next_visitor_distance + current_step)),
                    }
                });

            to_visit = to_visit
                .into_iter()
                .sorted_by_key(|(_, distance)| std::cmp::Reverse(*distance))
                .collect();
            visited.insert(visiting, current_step);
        }

        visited
            .into_iter()
            .filter_map(|(node, distance)| {
                if node != *origin && entrances_expanded.contains(&node) {
                    Some(((origin.clone(), node), distance))
                } else {
                    None
                }
            })
            .collect()
    }

    fn get_next_visitors_recursive(
        &self,
        origin: &RecursiveCoordinate,
        main_room: &Room,
        level: u32,
        cache: &mut HashMap<(char, u32), RoomMap>,
    ) -> Vec<(RecursiveCoordinate, usize)> {
        let mut result = Vec::new();
        let room_size = main_room.recursive.len();

        let other_side: Vec<(RecursiveCoordinate, usize)> = origin
            .other_side(room_size, level)
            .map(|other_value| (other_value, 1))
            .into_iter()
            .collect();
        result.extend(other_side);

        let room_name = main_room.recursive[origin.i][origin.j];
        let in_this_sub_room: Vec<(RecursiveCoordinate, usize)> = self
            .room_map(room_name, level - 1, cache)
            .paths
            .into_iter()
            .filter_map(
                |((origin_in_room_map, destination_in_room_map), distance)| {
                    let origin_in_room_map_expanded = RecursiveCoordinate {
                        i: origin.i,
                        j: origin.j,
                        inner_i: origin_in_room_map.0,
                        inner_j: origin_in_room_map.1,
                    };
                    let destination_in_room_map_expanded = RecursiveCoordinate {
                        i: origin.i,
                        j: origin.j,
                        inner_i: destination_in_room_map.0,
                        inner_j: destination_in_room_map.1,
                    };

                    if *origin == origin_in_room_map_expanded {
                        Some((destination_in_room_map_expanded, distance))
                    } else {
                        None
                    }
                },
            )
            .collect();
        result.extend(in_this_sub_room);

        result
    }

    pub fn get_room(&self, room_name: char) -> &Room {
        self.rooms
            .iter()
            .find(|room| room.name == room_name)
            .expect(&format!("Did not find room with name '{}'", room_name))
    }
}

impl fmt::Display for RoomSchematic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for room in &self.rooms {
            write!(f, "{}", room)?;
            writeln!(f)?;
        }
        Ok(())
    }
}

static NAME_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"Room \"([A-z,0-9])\":"#).unwrap());

// Assuming that the room is a square
impl Room {
    fn from_str(s: &str) -> io::Result<Room> {
        let [name_raw, recursive_raw, mundane_raw] = s.split("\n\n").collect_array().unwrap();

        let name: char = if let Some(caps) = NAME_REGEX.captures(name_raw) {
            let name_char: char = caps[1].chars().collect::<Vec<char>>()[0];
            Ok(name_char)
        } else {
            io::Result::Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Invalid input to build a Room name '{}'", name_raw),
            ))
        }?;

        let recursive = recursive_raw
            .split("\n")
            .map(|line| line.chars().collect::<Vec<char>>())
            .collect::<Vec<Vec<char>>>();

        let mundane = mundane_raw
            .split("\n")
            .map(|line| {
                line.chars()
                    .map(Tile::from_char)
                    .collect::<io::Result<Vec<Tile>>>()
            })
            .collect::<io::Result<Vec<Vec<Tile>>>>()?;

        Ok(Room {
            name,
            recursive,
            mundane,
        })
    }

    pub fn room_size(&self) -> usize {
        self.mundane.len()
    }

    fn mundane_room_map(&self) -> RoomMap {
        let initial_entrances: Vec<(usize, usize)> = vec![
            (0, self.mundane.len() / 2),
            (self.mundane.len() / 2, 0),
            (self.mundane.len() - 1, self.mundane.len() / 2),
            (self.mundane.len() / 2, self.mundane.len() - 1),
        ];

        let paths = initial_entrances
            .iter()
            .fold(HashMap::new(), |mut acc, &entrance| {
                acc.extend(self.get_paths_for_mundane_room(entrance, &initial_entrances));
                acc
            });

        let entrances = initial_entrances
            .into_iter()
            .filter(|entrance| paths.iter().any(|((origin, _), _)| origin == entrance))
            .collect();

        RoomMap { entrances, paths }
    }

    fn get_paths_for_mundane_room(
        &self,
        origin: (usize, usize),
        entrances: &Vec<(usize, usize)>,
    ) -> HashMap<((usize, usize), (usize, usize)), usize> {
        let mut to_visit: Vec<((usize, usize), usize)> = vec![(origin, 0)];
        let mut visited = HashMap::new();

        while let Some((visiting, current_step)) = to_visit.pop() {
            let next_visitors = vec![
                Some((visiting.0 + 1, visiting.1)),
                visiting
                    .0
                    .checked_sub(1)
                    .map(|visting_0_minus_1| (visting_0_minus_1, visiting.1)),
                Some((visiting.0, visiting.1 + 1)),
                visiting
                    .1
                    .checked_sub(1)
                    .map(|visting_1_minus_1| (visiting.0, visting_1_minus_1)),
            ]
            .into_iter()
            .flatten()
            .filter(|(i, j)| {
                *i < self.mundane.len()
                    && *j < self.mundane.len()
                    && self.mundane[*i][*j] == Tile::EmptySpace
                    && visited.get(&(*i, *j)).is_none()
            })
            .collect::<Vec<(usize, usize)>>();

            next_visitors
                .into_iter()
                .for_each(|next_visitor| to_visit.push((next_visitor, current_step + 1)));
            to_visit.iter().sorted_by_key(|(_, distance)| distance);
            visited.insert(visiting, current_step);
        }

        visited
            .into_iter()
            .filter_map(|(node, distance)| {
                if node != origin && entrances.contains(&node) {
                    Some(((origin, node), distance))
                } else {
                    None
                }
            })
            .collect()
    }
}

impl fmt::Display for Room {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Room \"{}\":", self.name)?;
        write!(f, "{:?}", self.recursive)?;
        writeln!(f)?;
        write!(f, "{:?}", self.mundane)?;
        writeln!(f)?;

        Ok(())
    }
}

impl Tile {
    fn from_char(c: char) -> io::Result<Tile> {
        match c {
            '#' => Ok(Tile::Wall),
            '.' => Ok(Tile::EmptySpace),
            other => io::Result::Err(io::Error::new(
                ErrorKind::NotFound,
                format!("Invalid tile '{}'", other),
            )),
        }
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Tile::Wall => write!(f, "#")?,
            Tile::EmptySpace => write!(f, ".")?,
        }
        Ok(())
    }
}
