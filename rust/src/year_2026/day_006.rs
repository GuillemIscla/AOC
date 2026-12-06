use crate::year_2026::day_006::grid_instruction::GridInstruction;
use parse::*;

mod grid_instruction;
mod parse;

#[allow(dead_code)]
pub fn part_1() {
    let grid_instructions = parse(None);
    let graph = GridInstruction::build_graph(grid_instructions);
    let grid = GridInstruction::build_grid(graph);

    let center_row_index = grid.len() / 2;

    let center_column_index = grid[center_row_index].len() / 2;

    println!("Part 1: {}", grid[center_row_index][center_column_index]);
}

#[allow(dead_code)]
pub fn part_2() {
    let grid_instructions = parse(None);
    let graph = GridInstruction::build_graph(grid_instructions);
    let grid = GridInstruction::build_grid(graph);

    // These are the coordinates to use for the sample
    // let true_coord_1: (usize, usize) = (11, 20);
    // let true_coord_3: (usize, usize) = (12, 20);
    // // let true_coord_7: (usize, usize) = (12, 22);

    let true_coord_1: (usize, usize) = (47, 30);
    let true_coord_2: (usize, usize) = (29, 59);
    // let true_coord_3: (usize, usize) = (56, 35); // Not used

    let tangled_coord_1: (usize, usize) = find_light(1, &grid);
    let tangled_coord_2: (usize, usize) = find_light(2, &grid);
    let tangled_coord_2026: (usize, usize) = find_light(2026, &grid);

    let true_vector_1_2 = vector(true_coord_1, true_coord_2);
    let tangled_vector_1_2 = vector(tangled_coord_1, tangled_coord_2);

    let conversion_vector = conversion_vector(true_vector_1_2, tangled_vector_1_2);

    let tangled_vector_1_2026 = vector(tangled_coord_1, tangled_coord_2026);
    let true_vector_1_2026 = (
        tangled_vector_1_2026.0 * conversion_vector.0,
        tangled_vector_1_2026.1 * conversion_vector.1,
    );

    let true_coord_2026 = (
        true_coord_1.0 as isize + true_vector_1_2026.0,
        true_coord_1.1 as isize + true_vector_1_2026.1,
    );

    println!("Part 2: {},{}", true_coord_2026.0, true_coord_2026.1);

    fn find_light(id: usize, grid: &Vec<Vec<usize>>) -> (usize, usize) {
        for (i, row) in grid.iter().enumerate() {
            for (j, id_in_grid) in row.iter().enumerate() {
                if *id_in_grid == id {
                    return (i, j);
                }
            }
        }
        panic!("Could not find coordinates for id '{}'", id);
    }

    fn vector(a: (usize, usize), b: (usize, usize)) -> (isize, isize) {
        (b.0 as isize - a.0 as isize, b.1 as isize - a.1 as isize)
    }

    fn conversion_vector(
        true_vector: (isize, isize),
        tangled_vector: (isize, isize),
    ) -> (isize, isize) {
        if true_vector.0.abs() == tangled_vector.0.abs()
            && true_vector.1.abs() == tangled_vector.1.abs()
        {
            return (
                true_vector.0 / tangled_vector.0,
                true_vector.1 / tangled_vector.1,
            );
        } else if true_vector.0.abs() == tangled_vector.1.abs()
            && true_vector.1.abs() == tangled_vector.0.abs()
        {
            return (
                true_vector.0 / tangled_vector.1,
                true_vector.1 / tangled_vector.0,
            );
        }

        panic!(
            "Inconsistent vectors {:?}, {:?}",
            true_vector, tangled_vector
        );
    }
}
