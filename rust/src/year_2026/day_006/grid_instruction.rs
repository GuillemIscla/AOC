use regex::Regex;
use std::{
    collections::{HashMap, HashSet},
    io::{self, ErrorKind},
};

#[derive(Debug)]
pub struct GridInstruction {
    id: usize,
    connected: Vec<usize>,
}

impl GridInstruction {
    pub fn from_str(s: String) -> io::Result<GridInstruction> {
        let insruction_regex = Regex::new(r"([0-9]+)\-([0-9,]+)+").unwrap();
        if let Some(caps) = insruction_regex.captures(&s) {
            let id = caps[1]
                .parse::<usize>()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            let connected = caps[2]
                .split(",")
                .map(|raw| {
                    raw.parse::<usize>()
                        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
                })
                .collect::<io::Result<Vec<usize>>>()?;
            return Ok(GridInstruction { id, connected });
        } else {
            return io::Result::Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Invalid input to build an instruction {}", s),
            ));
        }
    }

    pub fn build_graph(grid_instructions: Vec<GridInstruction>) -> HashMap<usize, HashSet<usize>> {
        let mut graph: HashMap<usize, HashSet<usize>> = HashMap::new();
        grid_instructions
            .into_iter()
            // We add the other vertex directions
            .flat_map(|GridInstruction { id, connected }| {
                let mut new_instructions: Vec<GridInstruction> = connected
                    .clone()
                    .into_iter()
                    .map(|neighbour| GridInstruction {
                        id: neighbour,
                        connected: vec![id],
                    })
                    .collect();
                new_instructions.push(GridInstruction { id, connected });
                new_instructions
            })
            .for_each(|GridInstruction { id, connected }| {
                let neighbours = match graph.get(&id) {
                    Some(neighbours) => neighbours,
                    None => &HashSet::new(),
                };

                let new_neighours = neighbours | &HashSet::from_iter(connected);
                graph.insert(id, new_neighours);
            });
        graph
    }

    pub fn build_grid(graph: HashMap<usize, HashSet<usize>>) -> Vec<Vec<usize>> {
        let mut grid: Vec<Vec<usize>> = Vec::new();
        let mut first_row: Vec<usize> = Vec::new();

        //Arbitrarialy pick a corner and name it top left
        let (top_left_light, tlf_neighours): (usize, HashSet<usize>) = graph
            .iter()
            .find_map(|(&light, neighbours)| {
                if neighbours.len() == 2 {
                    Some((light.clone(), neighbours.clone()))
                } else {
                    None
                }
            })
            .unwrap();



        //Arbitrarialy pick a light and decide that this is the one on the top
        first_row.push(top_left_light);
        let mut last_pushed = top_left_light;
        let mut next_to_push = *tlf_neighours.iter().next().unwrap();


        while let Some(neighbours) = graph.get(&next_to_push)
            && (neighbours.len() > 2)
        {
            first_row.push(next_to_push);
            let just_pushed = next_to_push;
            next_to_push = *neighbours
                .iter()
                .filter(|&neighbour| {
                    *neighbour != last_pushed
                        && graph
                            .get(neighbour)
                            .is_some_and(|next_neighours| next_neighours.len() <= 3)
                })
                .next()
                .unwrap();
            last_pushed = just_pushed;
        }
        first_row.push(next_to_push);

        grid.push(first_row);

        let mut previous_row_index = 0;


        while let Some(next_initial) = get_next_initial(&grid, &graph, previous_row_index) {
            let mut next_row: Vec<usize> = vec![next_initial];
            let mut previous_column_index = 0;
            while let Some(next_to_push) = get_next_to_push(&grid, &graph, &next_row, previous_row_index, previous_column_index) {
                next_row.push(next_to_push);
                previous_column_index += 1;
            }
            grid.push(next_row);
            previous_row_index += 1;
        }

        fn get_next_initial(
            grid: &Vec<Vec<usize>>,
            graph: &HashMap<usize, HashSet<usize>>,
            previous_row_index: usize,
        ) -> Option<usize> {
            graph
                .get(&grid[previous_row_index][0])
                .unwrap()
                .iter()
                .filter(|&&next_initial_candidate| 
                    match previous_row_index.checked_sub(1) {
                        Some(further_previous_row) => next_initial_candidate != grid[further_previous_row][0],
                        None => true,
                    } &&
                    next_initial_candidate != grid[previous_row_index][1]
                )
                .next()
                .copied()
        }

        fn get_next_to_push(
            grid: &Vec<Vec<usize>>,
            graph: &HashMap<usize, HashSet<usize>>,
            next_row: &Vec<usize>,
            previous_row_index: usize,
            previous_column_index: usize
        ) -> Option<usize> {
            if grid[previous_row_index].len() -1 == previous_column_index  {
                None
            }
            else {
                (
                    graph.get(&grid[previous_row_index][previous_column_index + 1]).unwrap() & 
                    graph.get(&next_row[previous_column_index]).unwrap()).iter()
                        .filter(|&&light| light != grid[previous_row_index][previous_column_index]
                ).next().copied()
            }
        }

        grid
    }
}
