use indoc::indoc;
use std::fs::File;
use std::io::{self, BufRead, ErrorKind};

use crate::year_2026::day_005::microwave_instruction::MicrowaveInstruction;

pub fn parse(sample: Option<i32>) -> Vec<MicrowaveInstruction> {
    parse_internal(sample).expect("Problems with parsing")
}

fn parse_internal(sample: Option<i32>) -> io::Result<Vec<MicrowaveInstruction>> {
    match sample {
        None => {
            let file_path = "inputs/year_2026/day_005.txt";
            let file: File = File::open(file_path)?;
            io::BufReader::new(file)
                .lines()
                .next()
                .unwrap()
                .unwrap()
                .split(" ")
                .map(|r| MicrowaveInstruction::from_str(r.to_owned()))
                .collect::<io::Result<Vec<MicrowaveInstruction>>>()
        }

        Some(0) => indoc! {"[9] [*9] [/2] [1->9] [oct] [bksp]"}
            .split(" ")
            .map(|s| MicrowaveInstruction::from_str(s.to_owned()))
            .collect::<io::Result<Vec<MicrowaveInstruction>>>(),

        Some(input) => {
            return io::Result::Err(io::Error::new(
                ErrorKind::NotFound,
                format!("Invalid input Some({})", input),
            ));
        }
    }
}
