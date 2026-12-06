use super::grid_instruction::GridInstruction;
use indoc::indoc;
use std::fs::File;
use std::io::{self, BufRead, ErrorKind};

pub fn parse(sample: Option<i32>) -> Vec<GridInstruction> {
    parse_internal(sample).expect("Problems with parsing")
}

fn parse_internal(sample: Option<i32>) -> io::Result<Vec<GridInstruction>> {
    match sample {
        None => {
            let file_path = "inputs/year_2026/day_006.txt";
            let file: File = File::open(file_path)?;
            io::BufReader::new(file)
                .lines()
                .map(|r| GridInstruction::from_str(r?.to_owned()))
                .collect::<io::Result<Vec<GridInstruction>>>()
        }

        Some(0) => indoc! {"7-8
                            6-9,8
                            1-4,6
                            5-7,6,2
                            9-2,4
                            3-1
                            8-3"}
        .split("\n")
        .map(|s| GridInstruction::from_str(s.to_owned()))
        .collect::<io::Result<Vec<GridInstruction>>>(),

        Some(input) => {
            return io::Result::Err(io::Error::new(
                ErrorKind::NotFound,
                format!("Invalid input Some({})", input),
            ));
        }
    }
}
