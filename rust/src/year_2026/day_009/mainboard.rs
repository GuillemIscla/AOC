use std::collections::{HashMap, HashSet};
use std::fmt;
use std::io::{self, ErrorKind};

#[derive(Debug, Clone, PartialEq)]
pub enum Tile {
    Obstruction,
    DamagedTrace,
    VerticalTrace,
    HorizontalTrace,
    FTrace,
    SevenTrace,
    LTrace,
    JTrace,
}

#[derive(Clone, PartialEq)]
enum Connect {
    Yes,
    No,
    Undefined,
}

#[derive(Debug, Clone)]
struct SubCircuit {
    start: (usize, usize),
    end: (usize, usize),
}

#[derive(Debug, Clone)]
struct DamagedArea {
    positions: HashSet<(usize, usize)>,
    solutions: Vec<DamagedAreaSolution>,
}

#[derive(Debug, Clone)]
struct DamagedAreaSolution {
    printed: HashMap<(usize, usize), Tile>,
    connections: Vec<((usize, usize), (usize, usize))>,
}

#[derive(Debug)]
enum SolutionApplyResult {
    DidNotCloseAny(Vec<SubCircuit>),
    ClosedButNotAll,
    ClosedAll,
}

#[derive(Debug)]
struct NormalizedMainboard {
    sub_circuits: Vec<SubCircuit>,
    damaged_areas: Vec<DamagedArea>,
}

#[derive(Debug, Clone, PartialEq)]
enum Direction {
    North,
    South,
    West,
    East,
}

impl Direction {
    fn opposite(&self) -> Direction {
        match self {
            Direction::North => Direction::South,
            Direction::South => Direction::North,
            Direction::West => Direction::East,
            Direction::East => Direction::West,
        }
    }

    fn go_from(&self, i: usize, j: usize) -> (usize, usize) {
        match self {
            Direction::North => (i - 1, j),
            Direction::South => (i + 1, j),
            Direction::West => (i, j - 1),
            Direction::East => (i, j + 1),
        }
    }
}

#[derive(Debug, Clone)]
struct Neighbours {
    north: Option<(Tile, usize, usize)>,
    south: Option<(Tile, usize, usize)>,
    west: Option<(Tile, usize, usize)>,
    east: Option<(Tile, usize, usize)>,
}

impl Connect {
    fn define(tile: Option<Tile>, direction: Direction) -> Connect {
        match (tile, direction) {
            (None, _) => Connect::No,
            (Some(Tile::Obstruction), _) => Connect::No,
            (Some(Tile::DamagedTrace), _) => Connect::Undefined,
            (Some(Tile::VerticalTrace), Direction::North) => Connect::Yes,
            (Some(Tile::VerticalTrace), Direction::South) => Connect::Yes,
            (Some(Tile::VerticalTrace), _) => Connect::No,
            (Some(Tile::HorizontalTrace), Direction::West) => Connect::Yes,
            (Some(Tile::HorizontalTrace), Direction::East) => Connect::Yes,
            (Some(Tile::HorizontalTrace), _) => Connect::No,
            (Some(Tile::FTrace), Direction::North) => Connect::Yes,
            (Some(Tile::FTrace), Direction::West) => Connect::Yes,
            (Some(Tile::FTrace), _) => Connect::No,
            (Some(Tile::SevenTrace), Direction::North) => Connect::Yes,
            (Some(Tile::SevenTrace), Direction::East) => Connect::Yes,
            (Some(Tile::SevenTrace), _) => Connect::No,
            (Some(Tile::LTrace), Direction::South) => Connect::Yes,
            (Some(Tile::LTrace), Direction::West) => Connect::Yes,
            (Some(Tile::LTrace), _) => Connect::No,
            (Some(Tile::JTrace), Direction::South) => Connect::Yes,
            (Some(Tile::JTrace), Direction::East) => Connect::Yes,
            (Some(Tile::JTrace), _) => Connect::No,
        }
    }

    fn yes_or_undefined(&self) -> bool {
        match self {
            Connect::No => false,
            _ => true,
        }
    }

    fn no_or_undefined(&self) -> bool {
        match self {
            Connect::Yes => false,
            _ => true,
        }
    }
}

impl Tile {
    fn fix_damaged(neighbours: Neighbours) -> Option<Tile> {
        match (
            Connect::define(neighbours.north.map(|s| s.0), Direction::North),
            Connect::define(neighbours.south.map(|s| s.0), Direction::South),
            Connect::define(neighbours.west.map(|s| s.0), Direction::West),
            Connect::define(neighbours.east.map(|s| s.0), Direction::East),
        ) {
            (Connect::Yes, Connect::Yes, _, _) => Some(Tile::VerticalTrace),
            (_, _, Connect::No, Connect::No) => Some(Tile::VerticalTrace),
            (Connect::Yes, _, Connect::Yes, _) => Some(Tile::JTrace),
            (_, Connect::No, _, Connect::No) => Some(Tile::JTrace),
            (Connect::Yes, _, _, Connect::Yes) => Some(Tile::LTrace),
            (_, Connect::No, Connect::No, _) => Some(Tile::LTrace),
            (_, Connect::Yes, Connect::Yes, _) => Some(Tile::SevenTrace),
            (Connect::No, _, _, Connect::No) => Some(Tile::SevenTrace),
            (_, Connect::Yes, _, Connect::Yes) => Some(Tile::FTrace),
            (Connect::No, _, Connect::No, _) => Some(Tile::FTrace),
            (_, _, Connect::Yes, Connect::Yes) => Some(Tile::HorizontalTrace),
            (Connect::No, Connect::No, _, _) => Some(Tile::HorizontalTrace),
            _ => None,
        }
    }

    fn connections(&self) -> Vec<Direction> {
        match self {
            Tile::Obstruction => Vec::new(),
            Tile::DamagedTrace => Vec::new(),
            Tile::VerticalTrace => vec![Direction::North, Direction::South],
            Tile::HorizontalTrace => vec![Direction::West, Direction::East],
            Tile::FTrace => vec![Direction::South, Direction::East],
            Tile::SevenTrace => vec![Direction::South, Direction::West],
            Tile::LTrace => vec![Direction::North, Direction::East],
            Tile::JTrace => vec![Direction::North, Direction::West],
        }
    }

    fn find_possibilities(neighbours: Neighbours) -> Vec<Tile> {
        let north_connect = Connect::define(neighbours.north.map(|s| s.0), Direction::North);
        let south_connect = Connect::define(neighbours.south.map(|s| s.0), Direction::South);
        let west_connect = Connect::define(neighbours.west.map(|s| s.0), Direction::West);
        let east_connect = Connect::define(neighbours.east.map(|s| s.0), Direction::East);

        let connects: Vec<Connect> = vec![
            north_connect.clone(),
            south_connect.clone(),
            west_connect.clone(),
            east_connect.clone(),
        ];

        let mut yes_count = 0;
        let mut no_count = 0;
        connects.into_iter().for_each(|c| {
            if c == Connect::Yes {
                yes_count += 1;
            }
            if c == Connect::No {
                no_count += 1;
            }
        });

        if yes_count > 2 || no_count > 2 {
            return Vec::new();
        }
        let mut candidates = match (&north_connect, &south_connect, &west_connect, &east_connect) {
            (Connect::Yes, Connect::Yes, _, _) => vec![Tile::VerticalTrace],
            (_, _, Connect::No, Connect::No) => vec![Tile::VerticalTrace],
            (Connect::Yes, _, Connect::Yes, _) => vec![Tile::JTrace],
            (_, Connect::No, _, Connect::No) => vec![Tile::JTrace],
            (Connect::Yes, _, _, Connect::Yes) => vec![Tile::LTrace],
            (_, Connect::No, Connect::No, _) => vec![Tile::LTrace],
            (_, Connect::Yes, Connect::Yes, _) => vec![Tile::SevenTrace],
            (Connect::No, _, _, Connect::No) => vec![Tile::SevenTrace],
            (_, Connect::Yes, _, Connect::Yes) => vec![Tile::FTrace],
            (Connect::No, _, Connect::No, _) => vec![Tile::FTrace],
            (_, _, Connect::Yes, Connect::Yes) => vec![Tile::HorizontalTrace],
            (Connect::No, Connect::No, _, _) => vec![Tile::HorizontalTrace],
            (Connect::Yes, Connect::No, _, _) => vec![Tile::LTrace, Tile::JTrace],
            (Connect::Yes, _, Connect::No, _) => vec![Tile::LTrace, Tile::VerticalTrace],
            (Connect::Yes, _, _, Connect::No) => vec![Tile::JTrace, Tile::VerticalTrace],
            (_, Connect::Yes, Connect::No, _) => vec![Tile::FTrace, Tile::VerticalTrace],
            (_, Connect::Yes, _, Connect::No) => vec![Tile::SevenTrace, Tile::VerticalTrace],
            (_, _, Connect::Yes, Connect::No) => vec![Tile::SevenTrace, Tile::JTrace],
            (Connect::No, Connect::Yes, _, _) => vec![Tile::FTrace, Tile::SevenTrace],
            (Connect::No, _, Connect::Yes, _) => vec![Tile::HorizontalTrace, Tile::SevenTrace],
            (Connect::No, _, _, Connect::Yes) => vec![Tile::HorizontalTrace, Tile::FTrace],
            (_, Connect::No, Connect::Yes, _) => vec![Tile::HorizontalTrace, Tile::JTrace],
            (_, Connect::No, _, Connect::Yes) => vec![Tile::HorizontalTrace, Tile::LTrace],
            (_, _, Connect::No, Connect::Yes) => vec![Tile::FTrace, Tile::LTrace],
            (Connect::Yes, _, _, _) => vec![Tile::LTrace, Tile::JTrace, Tile::VerticalTrace],
            (_, Connect::Yes, _, _) => vec![Tile::SevenTrace, Tile::FTrace, Tile::VerticalTrace],
            (_, _, Connect::Yes, _) => vec![Tile::SevenTrace, Tile::JTrace, Tile::HorizontalTrace],
            (_, _, _, Connect::Yes) => vec![Tile::LTrace, Tile::FTrace, Tile::HorizontalTrace],
            (Connect::No, _, _, _) => vec![Tile::HorizontalTrace, Tile::FTrace, Tile::SevenTrace],
            (_, Connect::No, _, _) => vec![Tile::HorizontalTrace, Tile::LTrace, Tile::JTrace],
            (_, _, Connect::No, _) => vec![Tile::VerticalTrace, Tile::FTrace, Tile::LTrace],
            (_, _, _, Connect::No) => vec![Tile::VerticalTrace, Tile::SevenTrace, Tile::JTrace],
            _ => vec![
                Tile::HorizontalTrace,
                Tile::VerticalTrace,
                Tile::FTrace,
                Tile::SevenTrace,
                Tile::LTrace,
                Tile::JTrace,
            ],
        };

        candidates.retain(|candidate| match candidate {
            Tile::Obstruction => true,
            Tile::DamagedTrace => true,
            Tile::VerticalTrace => {
                north_connect.yes_or_undefined()
                    && south_connect.yes_or_undefined()
                    && west_connect.no_or_undefined()
                    && east_connect.no_or_undefined()
            }
            Tile::HorizontalTrace => {
                north_connect.no_or_undefined()
                    && south_connect.no_or_undefined()
                    && west_connect.yes_or_undefined()
                    && east_connect.yes_or_undefined()
            }
            Tile::FTrace => {
                north_connect.no_or_undefined()
                    && south_connect.yes_or_undefined()
                    && west_connect.no_or_undefined()
                    && east_connect.yes_or_undefined()
            }
            Tile::SevenTrace => {
                north_connect.no_or_undefined()
                    && south_connect.yes_or_undefined()
                    && west_connect.yes_or_undefined()
                    && east_connect.no_or_undefined()
            }
            Tile::LTrace => {
                north_connect.yes_or_undefined()
                    && south_connect.no_or_undefined()
                    && west_connect.no_or_undefined()
                    && east_connect.yes_or_undefined()
            }
            Tile::JTrace => {
                north_connect.yes_or_undefined()
                    && south_connect.no_or_undefined()
                    && west_connect.yes_or_undefined()
                    && east_connect.no_or_undefined()
            }
        });
        candidates
    }
}

#[derive(Debug, Clone)]
pub struct Mainboard {
    tiles: Vec<Vec<Tile>>,
}

impl NormalizedMainboard {
    fn get_solution(&self) -> Option<HashMap<(usize, usize), Tile>> {
        if let Some((index, damaged_area)) = self
            .damaged_areas
            .iter()
            .enumerate()
            .find(|(_, damaged_area)| damaged_area.solutions.len() > 1)
        {
            damaged_area.solutions.iter().find_map(|solution| {
                match solution.apply(&self.sub_circuits) {
                    // Recursive case
                    SolutionApplyResult::DidNotCloseAny(sub_circuits) => {
                        let mut damaged_areas = self.damaged_areas.clone();
                        damaged_areas[index] = DamagedArea {
                            positions: damaged_area.positions.clone(),
                            solutions: vec![solution.clone()],
                        };

                        NormalizedMainboard {
                            sub_circuits,
                            damaged_areas,
                        }
                        .get_solution()
                    }
                    // We will end up with more than one closed circuit here
                    SolutionApplyResult::ClosedButNotAll => None,
                    // We will end up with more than one closed circuit here
                    SolutionApplyResult::ClosedAll if index < self.damaged_areas.len() - 1 => None,
                    // We actually finished. We call recursively to end in the base case.
                    SolutionApplyResult::ClosedAll => {
                        let sub_circuits = Vec::new();
                        let mut damaged_areas = self.damaged_areas.clone();
                        damaged_areas[index] = DamagedArea {
                            positions: damaged_area.positions.clone(),
                            solutions: vec![solution.clone()],
                        };
                        NormalizedMainboard {
                            sub_circuits,
                            damaged_areas,
                        }
                        .get_solution()
                    }
                }
            })
        } else {
            let mut result = HashMap::new();
            self.damaged_areas.iter().for_each(|damaged_area| {
                result.extend(damaged_area.solutions[0].printed.clone());
            });
            Some(result)
        }
    }

    fn from(mainboard: &Mainboard) -> NormalizedMainboard {
        let sub_circuits = SubCircuit::from(mainboard);

        let damaged_areas = DamagedArea::from(mainboard);
        NormalizedMainboard {
            sub_circuits,
            damaged_areas,
        }
    }
}

impl DamagedAreaSolution {
    fn from(
        positions_input: &HashSet<(usize, usize)>,
        mainboard: &Mainboard,
    ) -> Vec<DamagedAreaSolution> {
        let printeds: Vec<HashMap<(usize, usize), Tile>> =
            DamagedAreaSolution::get_printeds(positions_input, mainboard);

        printeds
            .into_iter()
            .filter(DamagedAreaSolution::has_not_inner_closed_circuits)
            .map(|printed| {
                let connections = DamagedAreaSolution::get_connections(&printed);
                DamagedAreaSolution {
                    printed,
                    connections,
                }
            })
            .collect()
    }

    fn has_not_inner_closed_circuits(printed: &HashMap<(usize, usize), Tile>) -> bool {
        !printed.iter().any(|(initial_position, tile)| {
            let tile_connections = tile.connections();
            let mut came_from = tile_connections.first().unwrap().clone().opposite();
            let mut current_position = came_from
                .opposite()
                .go_from(initial_position.0, initial_position.1);

            while let Some(current_tile_in_printed) = printed.get(&current_position) {
                let current_tile = &current_tile_in_printed.clone();
                if current_position == *initial_position {
                    return true;
                }
                let direction_to_go = current_tile
                    .connections()
                    .into_iter()
                    .find(|direction| *direction != came_from)
                    .unwrap();
                came_from = direction_to_go.opposite();
                current_position = direction_to_go.go_from(current_position.0, current_position.1);
            }

            false
        })
    }

    // get_printeds_internal is a pure brute force on how to fill a "hole" of damaged tiles
    // If we start trying closer tiles, we end up into conflics, or inconsistent solutions, much quicker
    // thus, this functions sorts the positions
    fn get_printeds(
        positions_input: &HashSet<(usize, usize)>,
        mainboard: &Mainboard,
    ) -> Vec<HashMap<(usize, usize), Tile>> {
        let mut positions = positions_input
            .clone()
            .into_iter()
            .collect::<Vec<(usize, usize)>>();
        positions.sort();
        DamagedAreaSolution::get_printeds_internal(&positions, mainboard)
    }

    fn get_printeds_internal(
        positions_input: &Vec<(usize, usize)>,
        mainboard: &Mainboard,
    ) -> Vec<HashMap<(usize, usize), Tile>> {
        let mut positions = positions_input.clone();
        if let Some(position) = positions.pop() {
            let neighbours = mainboard.get_neighbours(position.0, position.1);
            let possibilities = Tile::find_possibilities(neighbours.clone());
            possibilities
                .into_iter()
                .flat_map(|possibility| {
                    let mut mainboard_copy = mainboard.clone();
                    mainboard_copy.tiles[position.0][position.1] = possibility.clone();
                    DamagedAreaSolution::get_printeds_internal(&positions, &mainboard_copy)
                        .into_iter()
                        .map(|printed| {
                            let mut new_printed = HashMap::from(printed);
                            new_printed.insert(position, possibility.clone());
                            new_printed
                        })
                        .collect::<Vec<HashMap<(usize, usize), Tile>>>()
                })
                .collect()
        } else {
            vec![HashMap::new()]
        }
    }

    fn get_connections(
        printed_input: &HashMap<(usize, usize), Tile>,
    ) -> Vec<((usize, usize), (usize, usize))> {
        let mut connections = Vec::new();

        let mut printed = printed_input.clone();

        while let Some(((initial_i, initial_j), tile)) = printed.clone().into_iter().next() {
            let mut positions_in_circuit = Vec::new();
            let tile_connections = tile.connections();
            let [start_1, start_2] = tile_connections.as_slice() else {
                panic!("Expected exactly two connections");
            };

            fn go_on_direction(
                current_position_input: (usize, usize),
                came_from_input: Direction,
                positions_in_circuit: &mut Vec<(usize, usize)>,
                printed: &HashMap<(usize, usize), Tile>,
            ) -> (usize, usize) {
                let mut last_position = current_position_input;
                let mut current_position = current_position_input;
                let mut came_from = came_from_input;
                while let Some(current_tile) = printed.get(&current_position) {
                    positions_in_circuit.push(current_position);
                    let direction_to_go = current_tile
                        .connections()
                        .into_iter()
                        .find(|direction| *direction != came_from)
                        .unwrap();
                    came_from = direction_to_go.opposite();
                    last_position = current_position;
                    current_position =
                        direction_to_go.go_from(current_position.0, current_position.1);
                }

                last_position
            }

            let start = go_on_direction(
                (initial_i, initial_j),
                start_1.clone(),
                &mut positions_in_circuit,
                &printed,
            );

            let end = go_on_direction(
                (initial_i, initial_j),
                start_2.clone(),
                &mut positions_in_circuit,
                &printed,
            );

            connections.push((start, end));

            positions_in_circuit.into_iter().for_each(|(i, j)| {
                let _ = printed.remove(&(i, j));
            });
        }

        connections
    }

    fn apply(&self, sub_circuits_input: &Vec<SubCircuit>) -> SolutionApplyResult {
        let mut sub_circuits = sub_circuits_input.clone();
        for (a, b) in self.connections.iter() {
            let a_index = sub_circuits
                .iter()
                .enumerate()
                .find_map(|(index, sub_circuit)| {
                    if sub_circuit.contains(a) {
                        Some(index)
                    } else {
                        None
                    }
                })
                .unwrap();

            let b_index = sub_circuits
                .iter()
                .enumerate()
                .find_map(|(index, sub_circuit)| {
                    if sub_circuit.contains(b) {
                        Some(index)
                    } else {
                        None
                    }
                })
                .unwrap();

            if a_index != b_index {
                let a_circuit = sub_circuits.remove(std::cmp::max(a_index, b_index));
                let b_circuit = sub_circuits.remove(std::cmp::min(a_index, b_index));

                sub_circuits.push(a_circuit.join(b_circuit, a, b));
            } else {
                if sub_circuits.len() == 1 {
                    return SolutionApplyResult::ClosedAll;
                } else {
                    return SolutionApplyResult::ClosedButNotAll;
                }
            }
        }
        SolutionApplyResult::DidNotCloseAny(sub_circuits)
    }
}

impl DamagedArea {
    fn from(mainboard: &Mainboard) -> Vec<DamagedArea> {
        let mut damaged_areas = Vec::new();
        let mut mainboard_copy = mainboard.clone();

        while let Some((initial_i, initial_j)) = mainboard_copy.find_tile(true) {
            let mut to_visit = Vec::new();
            to_visit.push((initial_i, initial_j));
            let mut positions_in_area = HashSet::new();

            while let Some(current_position) = to_visit.pop() {
                positions_in_area.insert(current_position);
                let neighbours: Vec<(usize, usize)> = vec![
                    ((current_position.0 + 1) < mainboard.tiles.len())
                        .then_some((current_position.0 + 1, current_position.1)),
                    ((current_position.1 + 1) < mainboard.tiles.len())
                        .then_some((current_position.0, current_position.1 + 1)),
                    current_position
                        .0
                        .checked_sub(1)
                        .map(|new_i| (new_i, current_position.1)),
                    current_position
                        .1
                        .checked_sub(1)
                        .map(|new_j| (current_position.0, new_j)),
                ]
                .into_iter()
                .flatten()
                .filter(|(i, j)| {
                    mainboard.tiles[*i][*j] == Tile::DamagedTrace
                        && !positions_in_area.contains(&(*i, *j))
                        && !to_visit.contains(&(*i, *j))
                })
                .collect();

                neighbours.into_iter().for_each(|neighbour| {
                    to_visit.push(neighbour);
                });
            }

            let positions = positions_in_area.clone();
            let solutions = DamagedAreaSolution::from(&positions, mainboard);

            damaged_areas.push(DamagedArea {
                positions,
                solutions,
            });

            positions_in_area.into_iter().for_each(|(i, j)| {
                mainboard_copy.tiles[i][j] = Tile::Obstruction;
            });
        }

        damaged_areas
    }
}

impl SubCircuit {
    fn from(mainboard: &Mainboard) -> Vec<SubCircuit> {
        let mut sub_circuits = Vec::new();

        let mut mainboard_copy = mainboard.clone();

        while let Some((initial_i, initial_j)) = mainboard_copy.find_tile(false) {
            let mut positions_in_circuit = Vec::new();
            let connections = mainboard_copy.tiles[initial_i][initial_j].connections();
            let [start_1, start_2] = connections.as_slice() else {
                panic!("Expected exactly two connections");
            };

            fn go_on_direction(
                current_position_input: (usize, usize),
                current_tile_input: Tile,
                came_from_input: Direction,
                positions_in_circuit: &mut Vec<(usize, usize)>,
                mainboard: &mut Mainboard,
            ) -> (usize, usize) {
                let mut current_position = current_position_input;
                let mut current_tile = current_tile_input;
                let mut came_from = came_from_input;
                while current_tile != Tile::DamagedTrace {
                    positions_in_circuit.push(current_position);
                    let direction_to_go = current_tile
                        .connections()
                        .into_iter()
                        .find(|direction| *direction != came_from)
                        .unwrap();
                    came_from = direction_to_go.opposite();
                    current_position =
                        direction_to_go.go_from(current_position.0, current_position.1);

                    current_tile = mainboard.tiles[current_position.0][current_position.1].clone();
                }

                current_position
            }

            let start = go_on_direction(
                (initial_i, initial_j),
                mainboard_copy.tiles[initial_i][initial_j].clone(),
                start_1.clone(),
                &mut positions_in_circuit,
                &mut mainboard_copy,
            );

            let end = go_on_direction(
                (initial_i, initial_j),
                mainboard_copy.tiles[initial_i][initial_j].clone(),
                start_2.clone(),
                &mut positions_in_circuit,
                &mut mainboard_copy,
            );

            sub_circuits.push(SubCircuit { start, end });

            positions_in_circuit.into_iter().for_each(|(i, j)| {
                mainboard_copy.tiles[i][j] = Tile::Obstruction;
            });
        }

        sub_circuits
    }

    fn join(self, other: SubCircuit, a: &(usize, usize), b: &(usize, usize)) -> SubCircuit {
        if let (Some(start), Some(end)) = (self.get_other(a), other.get_other(b)) {
            SubCircuit { start, end }
        } else if let (Some(start), Some(end)) = (self.get_other(b), other.get_other(a)) {
            SubCircuit { start, end }
        } else {
            panic!("Cannot join self: {self:?}, other: {other:?}, a: {a:?}, b: {b:?}");
        }
    }

    fn get_other(&self, not_to_get: &(usize, usize)) -> Option<(usize, usize)> {
        if self.start == *not_to_get {
            Some(self.end)
        } else if self.end == *not_to_get {
            Some(self.start)
        } else {
            None
        }
    }

    fn contains(&self, what: &(usize, usize)) -> bool {
        self.start == *what || self.end == *what
    }
}

impl Mainboard {
    pub fn from_str(input: &str) -> io::Result<Mainboard> {
        let tiles = input
            .split("\n")
            .map(|line| {
                line.chars()
                    .map(|c| match c {
                        '#' => Ok(Tile::Obstruction),
                        '.' => Ok(Tile::DamagedTrace),
                        '|' => Ok(Tile::VerticalTrace),
                        '-' => Ok(Tile::HorizontalTrace),
                        'F' => Ok(Tile::FTrace),
                        '7' => Ok(Tile::SevenTrace),
                        'L' => Ok(Tile::LTrace),
                        'J' => Ok(Tile::JTrace),
                        other => {
                            return io::Result::Err(io::Error::new(
                                ErrorKind::NotFound,
                                format!("Invalid tile '{}'", other),
                            ));
                        }
                    })
                    .collect::<io::Result<Vec<Tile>>>()
            })
            .collect::<io::Result<Vec<Vec<Tile>>>>()?;

        Ok(Mainboard { tiles })
    }

    pub fn fix_into_single_circuit(&self) -> Option<Mainboard> {
        match NormalizedMainboard::from(self).get_solution() {
            Some(solution) => {
                let mut fixed_mainboard = self.clone();
                solution.into_iter().for_each(|((i, j), tile)| {
                    fixed_mainboard.tiles[i][j] = tile;
                });
                Some(fixed_mainboard)
            }
            None => None,
        }
    }

    pub fn fix_damaged(&mut self) {
        let mut changes: Vec<(usize, usize, Tile)> = Vec::new();
        let mut finished = false;
        while !finished {
            for (i, line) in self.tiles.iter().enumerate() {
                for (j, tile) in line.iter().enumerate() {
                    if *tile == Tile::DamagedTrace {
                        Tile::fix_damaged(self.get_neighbours(i, j))
                            .iter()
                            .for_each(|tile| changes.push((i, j, tile.clone())));
                    }
                }
            }

            finished = changes.is_empty();
            changes
                .into_iter()
                .for_each(|(i, j, tile)| self.tiles[i][j] = tile);
            changes = Vec::new();
        }
    }

    fn get_neighbours(&self, i: usize, j: usize) -> Neighbours {
        let north: Option<(Tile, usize, usize)> = if i == 0 {
            None
        } else {
            Some((self.tiles[i - 1][j].clone(), i - 1, j))
        };
        let south: Option<(Tile, usize, usize)> = if i == self.tiles.len() - 1 {
            None
        } else {
            Some((self.tiles[i + 1][j].clone(), i + 1, j))
        };
        let west: Option<(Tile, usize, usize)> = if j == 0 {
            None
        } else {
            Some((self.tiles[i][j - 1].clone(), i, j - 1))
        };
        let east: Option<(Tile, usize, usize)> = if j == self.tiles[0].len() - 1 {
            None
        } else {
            Some((self.tiles[i][j + 1].clone(), i, j + 1))
        };
        Neighbours {
            north,
            south,
            west,
            east,
        }
    }

    fn find_tile(&self, damaged: bool) -> Option<(usize, usize)> {
        self.tiles.iter().enumerate().find_map(|(i, line)| {
            line.iter()
                .enumerate()
                .find_map(|(j, tile)| {
                    if damaged && *tile == Tile::DamagedTrace {
                        Some(j)
                    } else if !damaged && *tile != Tile::DamagedTrace && *tile != Tile::Obstruction
                    {
                        Some(j)
                    } else {
                        None
                    }
                })
                .map(|j| (i, j))
        })
    }

    pub fn print_cost(&self) -> usize {
        let mut result = 0;
        self.tiles.iter().enumerate().for_each(|(i, row)| {
            row.iter().enumerate().for_each(|(j, tile)| match tile {
                Tile::Obstruction => result += 0,
                Tile::DamagedTrace => result += 0,
                Tile::VerticalTrace => result += 2 * (1 + i + j * 1000),
                Tile::HorizontalTrace => result += 3 * (1 + i + j * 1000),
                Tile::FTrace => result += 5 * (1 + i + j * 1000),
                Tile::SevenTrace => result += 7 * (1 + i + j * 1000),
                Tile::LTrace => result += 11 * (1 + i + j * 1000),
                Tile::JTrace => result += 13 * (1 + i + j * 1000),
            });
        });
        result
    }
}

impl fmt::Display for Mainboard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for line in &self.tiles {
            for tile in line {
                let symbol = match tile {
                    Tile::Obstruction => '#',
                    Tile::DamagedTrace => '.',
                    Tile::VerticalTrace => '|',
                    Tile::HorizontalTrace => '-',
                    Tile::FTrace => 'F',
                    Tile::SevenTrace => '7',
                    Tile::LTrace => 'L',
                    Tile::JTrace => 'J',
                };

                write!(f, "{}", symbol)?;
            }
            writeln!(f)?;
        }

        Ok(())
    }
}
