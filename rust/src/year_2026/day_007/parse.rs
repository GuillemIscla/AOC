use indoc::indoc;
use std::fs::File;
use std::io::{self, BufRead, ErrorKind};

use crate::year_2026::day_007::shovel_direction::ShovelDirection;

pub fn parse(sample: Option<i32>) -> Vec<ShovelDirection> {
    parse_internal(sample).expect("Problems with parsing")
}

fn parse_internal(sample: Option<i32>) -> io::Result<Vec<ShovelDirection>> {
    match sample {
        None => {
            let file_path = "inputs/year_2026/day_007.txt";
            let file: File = File::open(file_path)?;
            io::BufReader::new(file)
                .lines()
                .map(|r| ShovelDirection::from_str(r?))
                .collect::<io::Result<Vec<ShovelDirection>>>()
        }

        Some(0) => indoc! {"A is at 10606,13707
                            B is +17,-161 from A
                            C is -91,+60 from D
                            E is at 10379,13888
                            G is +0,-0 from H
                            SHOVEL is between F and C
                            F is at 9960,13817
                            D is between E and B"}
        .split("\n")
        .map(|s| ShovelDirection::from_str(s.to_owned()))
        .collect::<io::Result<Vec<ShovelDirection>>>(),

        Some(input) => {
            return io::Result::Err(io::Error::new(
                ErrorKind::NotFound,
                format!("Invalid input Some({})", input),
            ));
        }
    }
}
