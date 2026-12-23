use core::panic;
use std::{
    collections::{HashMap, HashSet, VecDeque},
    fmt,
    io::{self, ErrorKind},
};

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
struct RobotsInPath {
    positions: Vec<(usize, usize)>,
    path: String,
    steps: usize,
}

#[derive(Debug)]
struct PathAccounting {
    min_distances: HashMap<(usize, usize), usize>,
    to_visit: HashMap<usize, HashSet<RobotsInPath>>,
    visited: HashSet<Vec<(usize, usize)>>,
}

#[derive(PartialEq)]
pub enum Spot {
    Robot,
    Path,
    Cristal,
    Shelter,
}

impl Spot {
    fn from_char(s: char) -> io::Result<Spot> {
        match s {
            '@' => Ok(Spot::Robot),
            '.' => Ok(Spot::Path),
            '#' => Ok(Spot::Cristal),
            'S' => Ok(Spot::Shelter),
            other => {
                return io::Result::Err(io::Error::new(
                    ErrorKind::NotFound,
                    format!("Invalid tile '{}'", other),
                ));
            }
        }
    }
}

impl fmt::Display for Spot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Spot::Robot => write!(f, "{}", '@')?,
            Spot::Path => write!(f, "{}", '.')?,
            Spot::Cristal => write!(f, "{}", '#')?,
            Spot::Shelter => write!(f, "{}", 'S')?,
        }

        Ok(())
    }
}

pub struct LakeRegion {
    spots: Vec<Vec<Spot>>,
}

#[derive(Clone)]
pub enum RobotInstruction {
    Up,
    Down,
    Left,
    Right,
}

impl RobotInstruction {
    fn go(&self, i: usize, j: usize) -> (usize, usize) {
        match self {
            RobotInstruction::Up => (i - 1, j),
            RobotInstruction::Down => (i + 1, j),
            RobotInstruction::Left => (i, j - 1),
            RobotInstruction::Right => (i, j + 1),
        }
    }

    fn to_str(&self) -> &str {
        match self {
            RobotInstruction::Up => "U",
            RobotInstruction::Down => "D",
            RobotInstruction::Left => "L",
            RobotInstruction::Right => "R",
        }
    }

    fn append_from_path(&self, path: &str) -> String {
        let mut new_path = path.to_owned();
        new_path.push_str(self.to_str());
        new_path
    }
}

impl fmt::Display for RobotInstruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RobotInstruction::Up => write!(f, "{}", 'U')?,
            RobotInstruction::Down => write!(f, "{}", 'D')?,
            RobotInstruction::Left => write!(f, "{}", 'L')?,
            RobotInstruction::Right => write!(f, "{}", 'R')?,
        }

        Ok(())
    }
}

impl PathAccounting {
    fn new(min_distances: HashMap<(usize, usize), usize>) -> PathAccounting {
        PathAccounting {
            min_distances,
            to_visit: HashMap::new(),
            visited: HashSet::new(),
        }
    }

    fn insert_visited(&mut self, new_visited: RobotsInPath) {
        self.visited.insert(new_visited.positions);
    }

    fn is_visited(&self, positions: &Vec<(usize, usize)>) -> bool {
        self.visited.contains(positions)
    }

    fn insert_to_visit(&mut self, robots_in_path: RobotsInPath) {
        let weight = *robots_in_path
            .positions
            .iter()
            .flat_map(|robot_in_path| self.min_distances.get(robot_in_path))
            .max()
            .unwrap()
            + robots_in_path.steps;

        match self.to_visit.get_mut(&weight) {
            Some(same_weight) => {
                same_weight.insert(robots_in_path);
            }
            None => {
                let same_weight = HashSet::from_iter(vec![robots_in_path]);
                self.to_visit.insert(weight, same_weight);
            }
        };
    }

    fn new_candidate(&mut self) -> Option<RobotsInPath> {
        if let Some(min_weight) = self.to_visit.keys().min().cloned() {
            if let Some(same_weight) = self.to_visit.get_mut(&min_weight) {
                let result = same_weight.extract_if(|_| true).next();
                if same_weight.is_empty() {
                    let _ = self.to_visit.remove(&min_weight);
                }
                result
            } else {
                None
            }
        } else {
            None
        }
    }
}

impl LakeRegion {
    pub fn from_str(s: &str) -> io::Result<LakeRegion> {
        let spots = s
            .split("\n")
            .into_iter()
            .map(|line| {
                line.chars()
                    .map(Spot::from_char)
                    .collect::<io::Result<Vec<Spot>>>()
            })
            .collect::<io::Result<Vec<Vec<Spot>>>>()?;

        Ok(LakeRegion { spots })
    }

    pub fn instructions_count_to_shelters(&self) -> usize {
        self.get_spot(Spot::Robot)
            .into_iter()
            .map(|robot| self.one_robot_to_shelter(robot))
            .sum()
    }

    //Just Dijkstra it out
    fn one_robot_to_shelter(&self, initial: (usize, usize)) -> usize {
        let mut paths: VecDeque<Vec<(usize, usize)>> = VecDeque::from(vec![vec![initial.clone()]]);

        while let Some(mut path) = paths.pop_front() {
            let (last_spot_i, last_spot_j) = path.pop().expect("Got a path with zero elements");
            let new_spots = vec![
                RobotInstruction::Up,
                RobotInstruction::Down,
                RobotInstruction::Left,
                RobotInstruction::Right,
            ]
            .into_iter()
            .filter_map(|robot_instruction| {
                let (next_i, next_j) = robot_instruction.go(last_spot_i, last_spot_j);
                if (self.spots[next_i][next_j] == Spot::Path
                    || self.spots[next_i][next_j] == Spot::Shelter)
                    && !path.contains(&(next_i, next_j))
                {
                    Some((next_i, next_j))
                } else {
                    None
                }
            })
            .collect::<Vec<(usize, usize)>>();

            for new_spot in &new_spots {
                let mut new_path = path.clone();
                new_path.push((last_spot_i, last_spot_j));
                new_path.push(new_spot.clone());
                let path_ended = self.spots[new_spot.0][new_spot.1] == Spot::Shelter;
                paths.push_back(new_path);
                if path_ended {
                    return paths[paths.len() - 1].len() - 1;
                }
            }

            paths.make_contiguous().sort_by_key(|v| v.len());
        }

        panic!("Cannot get robot in '{:?}' to shelter", initial);
    }

    pub fn broadcast_instructions_count_to_shelters(&self) -> usize {
        let mut min_distances: HashMap<(usize, usize), usize> = HashMap::new();
        self.get_spot(Spot::Shelter)
            .into_iter()
            .map(|initial| self.get_min_distances(initial))
            .for_each(|min_from_shelter| {
                min_distances.extend(min_from_shelter);
            });

        let mut path_accounting = PathAccounting::new(min_distances);

        path_accounting.insert_to_visit(RobotsInPath {
            positions: self.get_spot(Spot::Robot),
            path: "".to_owned(),
            steps: 0,
        });
        self.all_robots_to_shelters(&mut path_accounting).unwrap()
    }

    // Dijkstra all the distances you can reach
    fn get_min_distances(&self, initial: (usize, usize)) -> HashMap<(usize, usize), usize> {
        let mut min_distances = HashMap::new();

        min_distances.insert(initial, 0);

        let mut paths: VecDeque<Vec<(usize, usize)>> = VecDeque::from(vec![vec![initial.clone()]]);

        while let Some(path) = paths.pop_front() {
            let (last_position_i, last_position_j) =
                path.last().expect("Got a path with zero elements");

            vec![
                RobotInstruction::Up,
                RobotInstruction::Down,
                RobotInstruction::Left,
                RobotInstruction::Right,
            ]
            .into_iter()
            .for_each(|robot_instruction| {
                let (go_i, go_j) = robot_instruction.go(*last_position_i, *last_position_j);

                if self.spots[go_i][go_j] != Spot::Cristal
                    && !min_distances.contains_key(&(go_i, go_j))
                {
                    min_distances.insert((go_i, go_j), path.len());
                    let mut new_path = path.clone();
                    new_path.push((go_i, go_j));
                    paths.push_back(new_path);
                }
            });

            paths.make_contiguous().sort_by_key(|v| v.len());
        }

        min_distances
    }

    // Dijkstra gets upgraded to A* with heuristic = robot that takes the max time. Since is it at least what is going to take.
    fn all_robots_to_shelters(&self, path_accounting: &mut PathAccounting) -> Option<usize> {
        while let Some(current_robot_in_path) = path_accounting.new_candidate() {
            if !path_accounting.is_visited(&current_robot_in_path.positions) {
                let mut new_robots_in_paths = vec![
                    RobotInstruction::Up,
                    RobotInstruction::Down,
                    RobotInstruction::Left,
                    RobotInstruction::Right,
                ]
                .into_iter()
                .filter_map(|robot_instruction| {
                    let positions = current_robot_in_path
                        .positions
                        .iter()
                        .map(|(i, j)| {
                            let (go_i, go_j) = robot_instruction.go(*i, *j);
                            if self.spots[go_i][go_j] == Spot::Cristal {
                                (*i, *j)
                            } else {
                                (go_i, go_j)
                            }
                        })
                        .collect::<Vec<(usize, usize)>>();

                    if positions != current_robot_in_path.positions
                        && !path_accounting.is_visited(&positions)
                    {
                        Some(RobotsInPath {
                            positions,
                            path: robot_instruction.append_from_path(&current_robot_in_path.path),
                            steps: current_robot_in_path.steps + 1,
                        })
                    } else {
                        None
                    }
                })
                .collect::<Vec<RobotsInPath>>();

                new_robots_in_paths.dedup();

                for new_robots_in_path in &new_robots_in_paths {
                    let mut all_in_shelter = true;
                    new_robots_in_path.positions.iter().for_each(|(i, j)| {
                        if self.spots[*i][*j] != Spot::Shelter {
                            all_in_shelter = false;
                        }
                    });
                    path_accounting.insert_to_visit(new_robots_in_path.clone());

                    if all_in_shelter {
                        return Some(new_robots_in_path.steps);
                    }
                }

                path_accounting.insert_visited(current_robot_in_path);
            }
        }

        panic!("Cannot get robots into shelter");
    }

    fn get_spot(&self, what: Spot) -> Vec<(usize, usize)> {
        let mut robots = Vec::new();

        for (i, line) in self.spots.iter().enumerate() {
            for (j, spot) in line.iter().enumerate() {
                if *spot == what {
                    robots.push((i, j))
                }
            }
        }
        robots
    }
}

impl fmt::Display for LakeRegion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for line in &self.spots {
            for spot in line {
                write!(f, "{}", spot)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
