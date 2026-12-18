use indoc::indoc;
use std::fs::File;
use std::io::{self, ErrorKind, Read};

use crate::year_2026::day_008::seed_and_password_parameters::SeedAndPasswordParameters;

pub fn parse(sample: Option<i32>) -> SeedAndPasswordParameters {
    parse_internal(sample).expect("Problems with parsing")
}

fn parse_internal(sample: Option<i32>) -> io::Result<SeedAndPasswordParameters> {
    match sample {
        None => {
            let file_path = "inputs/year_2026/day_008.txt";
            let file: File = File::open(file_path)?;
            let mut s = String::new();
            io::BufReader::new(file).read_to_string(&mut s)?;
            SeedAndPasswordParameters::from_str(s)
        }

        Some(0) => {
            let input = indoc! {"Seed: abcde
                                       Password start: 60
                                       Password length: 8"};
            SeedAndPasswordParameters::from_str(input.to_owned())
        }

        Some(input) => {
            return io::Result::Err(io::Error::new(
                ErrorKind::NotFound,
                format!("Invalid input Some({})", input),
            ));
        }
    }
}
