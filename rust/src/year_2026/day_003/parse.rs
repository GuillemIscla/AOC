use super::forest::Forest;
use indoc::indoc;
use std::fs::File;
use std::io::ErrorKind;
use std::io::{self, BufRead};

pub fn parse(sample: Option<i32>) -> Forest {
    parse_internal(sample).expect("Problems with parsing")
}

fn parse_internal(sample: Option<i32>) -> io::Result<Forest> {
    let raw: Vec<Vec<char>> = match sample {
        None => {
            let file_path = "inputs/year_2026/day_003.txt";
            let file: File = File::open(file_path)?;
            io::BufReader::new(file)
                .lines()
                .map(|line| line.unwrap().chars().collect::<Vec<char>>())
                .collect::<Vec<Vec<char>>>()
        }

        Some(0) => indoc! {"#...#
                            .....
                            .....
                            .....
                            #...#"}
        .split("\n")
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>(),
        Some(1) => indoc! {".#..#
                            .....
                            .....
                            .#..#
                            ....."}
        .split("\n")
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>(),
        Some(2) => indoc! {".....
                            .....
                            .##..
                            .##..
                            ....."}
        .split("\n")
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>(),
        Some(3) => indoc! {"#.###
                            .##.#
                            ##.##
                            .#.#.
                            .##.#"}
        .split("\n")
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>(),
        Some(4) => indoc! {"#..#
                            .##.
                            .##.
                            #..#"}
        .split("\n")
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>(),
        Some(5) => indoc! {"#...#
                            .....
                            ..#.#
                            .....
                            #.#.#"}
        .split("\n")
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>(),
        Some(6) => indoc! {"#...#..
                            .......
                            ..#...#
                            .......
                            #...#..
                            .......
                            ..#...#
                            "}
        .split("\n")
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>(),
        Some(7) => indoc! {".##..
                            .##.#
                            .....
                            #.##.
                            ..##."}
        .split("\n")
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>(),
        Some(8) => indoc! {"#.#.#
                            .....
                            #.#.#
                            .....
                            #.#.#"}
        .split("\n")
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>(),
        Some(9) => indoc! {"#####
                            #####
                            #####
                            #####
                            #####"}
        .split("\n")
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>(),
        Some(10) => indoc! {"#...#
                            .....
                            .....
                            .....
                            #...#"}
        .split("\n")
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>(),
        Some(11) => indoc! {".#...
                            ....#
                            .....
                            #....
                            ...#."}
        .split("\n")
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>(),
        Some(12) => indoc! {"..#..
                            .....
                            #...#
                            .....
                            ..#.."}
        .split("\n")
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>(),
        Some(13) => indoc! {"....#..
                            .......
                            #......
                            .......
                            ......#
                            .......
                            ..#...."}
        .split("\n")
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>(),
        Some(14) => indoc! {"#..#..#
                            .......
                            .......
                            #..#..#
                            .......
                            .......
                            #..#..#"}
        .split("\n")
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>(),
        Some(15) => indoc! {"..#....
                            ....#..
                            .#....#
                            ...#...
                            #....#.
                            ..#....
                            ....#.."}
        .split("\n")
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>(),
        Some(16) => indoc! {"#.###
                            .##.#
                            ##.##
                            .#.#.
                            .##.#"}
        .split("\n")
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>(),
        Some(17) => indoc! {"#######
                            #######
                            #######
                            #######
                            #######
                            #######
                            #######"}
        .split("\n")
        .map(|line| line.chars().collect::<Vec<char>>())
        .collect::<Vec<Vec<char>>>(),
        Some(input) => {
            return io::Result::Err(io::Error::new(
                ErrorKind::NotFound,
                format!("Invalid input Some({})", input),
            ));
        }
    };
    io::Result::Ok(Forest::from(raw))
}
