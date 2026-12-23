use indoc::indoc;
use std::fs::File;
use std::io::{self, ErrorKind, Read};

use crate::year_2026::day_010::lake_region::LakeRegion;

pub fn parse(sample: Option<i32>) -> Vec<LakeRegion> {
    parse_internal(sample).expect("Problems with parsing")
}

fn parse_internal(sample: Option<i32>) -> io::Result<Vec<LakeRegion>> {
    match sample {
        None => {
            let file_path = "inputs/year_2026/day_010.txt";
            let file: File = File::open(file_path)?;
            let mut s = String::new();
            io::BufReader::new(file).read_to_string(&mut s)?;
            s.split("\n\n").map(LakeRegion::from_str).collect()
        }

        Some(0) => {
            let input = indoc! {"###################
                                       #@#...#@....#@....#
                                       #.#.#.#.###.#.#####
                                       #...#.#.#.#.#.#...#
                                       #.#####.#.#.#.#.#.#
                                       #....S#...#S#...#S#
                                       ###################

                                       #########################
                                       #@..#.#@....#@..#.#@....#
                                       #.###.#.#####.#.#.#####.#
                                       #.....#.#...#.#.#.#.#...#
                                       #####.#.#.###.###.#.#.###
                                       #....S#....S#....S#....S#
                                       #########################

                                       #########################
                                       #@..#...#@....#.#@......#
                                       #.#.#.#.#.#####.#.#.#####
                                       #.#...#.#.#.....#.#.....#
                                       #.#######.#.###.#.#####.#
                                       #...#...#.#...#.#.#...#.#
                                       #.#.#.###.###.#.#.###.#.#
                                       #.#....S#.....#S#...#..S#
                                       #########################"};
            input.split("\n\n").map(LakeRegion::from_str).collect()
        }

        Some(1) => {
            let input = indoc! {"#######
                                       #@#@#@#
                                       #.#.#.#
                                       #.#.#.#
                                       #S#S#S#
                                       #######"};
            input.split("\n\n").map(LakeRegion::from_str).collect()
        }

        Some(2) => {
            let input = indoc! {"###################
                                       #@#...#@....#.....#
                                       #.#.#.#.###.#.#####
                                       #...#.#.#.#.#.#...#
                                       #.#####.#.#.#.#.#.#
                                       #....S#...#S#...#.#
                                       ###################"};

            input.split("\n\n").map(LakeRegion::from_str).collect()
        }

        Some(3) => {
            let input = indoc! {"#########################################################################
                                       #@....#.....#.....#.#...#...#.#.....#@..#.#.....#.#.#.#.#...#.#...#.#...#
                                       #####.###.#.#####.#.#.#.#.###.#.###.#.###.#.###.#.#.#.#.#.#.#.###.#.#.#.#
                                       #...#.#.#.#.#.....#...#.#.#...#...#.#.#...#...#.#...#.#...#.#.#...#...#.#
                                       #.###.#.###.#.###.#.#####.#.#.###.###.###.###.#.#.###.#####.#.#.###.###.#
                                       #....S#....S#.#..S#....S#...#S#....S#....S#...#S#....S#....S#....S#.#..S#
                                       #########################################################################"};

            input.split("\n\n").map(LakeRegion::from_str).collect()
        }
        Some(input) => {
            return io::Result::Err(io::Error::new(
                ErrorKind::NotFound,
                format!("Invalid input Some({})", input),
            ));
        }
    }
}
