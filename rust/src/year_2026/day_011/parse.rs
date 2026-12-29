use indoc::indoc;
use std::fs::File;
use std::io::{self, BufRead, ErrorKind};

use crate::year_2026::day_011::program_instruction::ProgramInstruction;

pub fn parse(sample: Option<i32>) -> Vec<ProgramInstruction> {
    parse_internal(sample).expect("Problems with parsing")
}

fn parse_internal(sample: Option<i32>) -> io::Result<Vec<ProgramInstruction>> {
    match sample {
        None => {
            let file_path = "inputs/year_2026/day_011.txt";
            let file: File = File::open(file_path)?;
            io::BufReader::new(file)
                .lines()
                .map(|r| ProgramInstruction::from_str(&r?))
                .collect::<io::Result<Vec<ProgramInstruction>>>()
        }

        Some(0) => indoc! {"acc = acc + 48 if acc < 460
                            acc = 1538 - acc
                            acc = 2109 - acc if acc > 1055
                            acc = acc + 513
                            acc = acc + -8 if acc > 1554
                            acc = 3937 - acc
                            acc = 4773 - acc if acc > 2385
                            acc = acc + 1 if acc > 2380
                            acc = 4765 - acc if acc < 2382
                            acc = acc + -1 if acc < 2384
                            acc = 4769 - acc if acc < 2385
                            acc = acc + -359"}
        .split("\n")
        .map(|s| ProgramInstruction::from_str(s))
        .collect::<io::Result<Vec<ProgramInstruction>>>(),

        Some(1) => indoc! {"acc = acc + 4769 if acc > 2385"}
            .split("\n")
            .map(|s| ProgramInstruction::from_str(s))
            .collect::<io::Result<Vec<ProgramInstruction>>>(),

        Some(2) => indoc! {"acc = acc + 4769 if acc < 2385"}
            .split("\n")
            .map(|s| ProgramInstruction::from_str(s))
            .collect::<io::Result<Vec<ProgramInstruction>>>(),

        Some(3) => indoc! {"acc = acc + -4769 if acc > 2385"}
            .split("\n")
            .map(|s| ProgramInstruction::from_str(s))
            .collect::<io::Result<Vec<ProgramInstruction>>>(),

        Some(4) => indoc! {"acc = acc + -4769 if acc < 2385"}
            .split("\n")
            .map(|s| ProgramInstruction::from_str(s))
            .collect::<io::Result<Vec<ProgramInstruction>>>(),

        Some(5) => indoc! {"acc = 4769 - acc if acc > 2386"}
            .split("\n")
            .map(|s| ProgramInstruction::from_str(s))
            .collect::<io::Result<Vec<ProgramInstruction>>>(),

        Some(6) => indoc! {"acc = 4769 - acc if acc < 2386"}
            .split("\n")
            .map(|s| ProgramInstruction::from_str(s))
            .collect::<io::Result<Vec<ProgramInstruction>>>(),

        Some(7) => indoc! {"acc = -4769 - acc if acc > 2386"}
            .split("\n")
            .map(|s| ProgramInstruction::from_str(s))
            .collect::<io::Result<Vec<ProgramInstruction>>>(),

        Some(8) => indoc! {"acc = -4769 - acc if acc < 2386"}
            .split("\n")
            .map(|s| ProgramInstruction::from_str(s))
            .collect::<io::Result<Vec<ProgramInstruction>>>(),

        Some(9) => indoc! {"acc = 4773 - acc if acc > 2385"}
            .split("\n")
            .map(|s| ProgramInstruction::from_str(s))
            .collect::<io::Result<Vec<ProgramInstruction>>>(),

        Some(10) => indoc! {"acc = acc + 48 if acc < 460
                             acc = 1538 - acc
                             acc = 2109 - acc if acc > 1055"}
        .split("\n")
        .map(|s| ProgramInstruction::from_str(s))
        .collect::<io::Result<Vec<ProgramInstruction>>>(),

        Some(input) => {
            return io::Result::Err(io::Error::new(
                ErrorKind::NotFound,
                format!("Invalid input Some({})", input),
            ));
        }
    }
}
