use color::Color;
use parse::*;

mod color;
mod parse;

#[allow(dead_code)]
pub fn part_1() {
    let program = parse(None);
    let field_segment = vec![
        Color::Red,
        Color::Orange,
        Color::Yellow,
        Color::Green,
        Color::Blue,
        Color::Violet,
    ];

    let mut in_field_segment = 0;

    let mut travelled = 0;

    program.into_iter().for_each(|pp| {
        travelled += 1;
        in_field_segment += 1;
        if in_field_segment >= field_segment.len() {
            in_field_segment = 0;
        }
        while pp != field_segment[in_field_segment] {
            travelled += 1;
            in_field_segment += 1;
            if in_field_segment >= field_segment.len() {
                in_field_segment = 0;
            }
        }
    });

    println!("Part 1: {}", travelled);
}

#[allow(dead_code)]
pub fn part_2() {
    let program = parse(None);

    fn make_arrangement(first_in_arrangement: Color, program: Vec<Color>) -> i32 {
        let mut program_rearranged: Vec<Color> = Vec::new();
        let field_segment = vec![
            Color::Red,
            Color::Orange,
            Color::Yellow,
            Color::Green,
            Color::Blue,
            Color::Violet,
        ];

        let mut program_by_color: Vec<(Color, usize, bool)> = field_segment
            .clone()
            .into_iter()
            .map(|color_in_segment| {
                (
                    color_in_segment.clone(),
                    program
                        .iter()
                        .filter(|c| **c == color_in_segment.clone())
                        .count(),
                    false,
                )
            })
            .collect();
        let mut to_add: Option<(Color, usize)> =
            program_by_color.iter().find_map(|(c, count, _)| {
                if *c == first_in_arrangement {
                    Some((first_in_arrangement.clone(), *count))
                } else {
                    None
                }
            });
        if to_add.is_none() {
            return 0;
        }
        while let Some((color_to_add, how_many_to_add)) = to_add.clone() {
            let mut vec_to_add = vec![color_to_add.clone(); how_many_to_add];
            to_add = next_to_add(color_to_add, &mut program_by_color);
            program_rearranged.append(&mut vec_to_add);
        }

        fn next_to_add(
            color_to_add: Color,
            program_by_color: &mut Vec<(Color, usize, bool)>,
        ) -> Option<(Color, usize)> {
            let initial_index = program_by_color
                .iter()
                .position(|(c, _, _)| *c == color_to_add)
                .unwrap();
            program_by_color[initial_index].2 = true;
            let mut current_index: usize = initial_index;
            if current_index == 0 {
                current_index = program_by_color.len()
            }
            current_index = current_index.strict_sub(1);
            while program_by_color[current_index].2 || program_by_color[current_index].1 == 0 {
                if current_index == 0 {
                    current_index = program_by_color.len()
                }
                current_index = current_index.strict_sub(1);
                if program_by_color[current_index].0 == color_to_add {
                    return None;
                }
            }
            Some((
                program_by_color[current_index].0.clone(),
                program_by_color[current_index].1,
            ))
        }

        let mut in_field_segment = 0;

        let mut travelled = 0;

        program_rearranged.into_iter().for_each(|pp| {
            travelled += 1;
            in_field_segment += 1;
            if in_field_segment >= field_segment.len() {
                in_field_segment = 0;
            }
            while pp != field_segment[in_field_segment] {
                travelled += 1;
                in_field_segment += 1;
                if in_field_segment >= field_segment.len() {
                    in_field_segment = 0;
                }
            }
        });

        travelled
    }

    let max_travelled = vec![
        Color::Red,
        Color::Orange,
        Color::Yellow,
        Color::Green,
        Color::Blue,
        Color::Violet,
    ]
    .iter()
    .map(|c| make_arrangement(c.clone(), program.clone()))
    .max()
    .unwrap_or(0);

    println!("Part 2: {}", max_travelled);
}
