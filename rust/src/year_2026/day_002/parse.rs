use super::color::Color;
use indoc::indoc;
use std::fs::File;
use std::io::{self, BufRead, ErrorKind};

pub fn parse(sample: Option<i32>) -> Vec<Color> {
    parse_internal(sample).expect("Problems with parsing")
}

fn parse_internal(sample: Option<i32>) -> io::Result<Vec<Color>> {
    let raw_vec: Vec<char> = match sample {
        None => {
            let file_path = "inputs/year_2026/day_002.txt";
            let file: File = File::open(file_path)?;
            io::BufReader::new(file)
                .lines()
                .collect::<io::Result<Vec<String>>>()?[0]
                .chars()
                .collect()
        }

        Some(0) => indoc! {"roygbv"}.chars().collect(),
        Some(1) => indoc! {"vbgyor"}.chars().collect(),
        Some(2) => indoc! {"vvvvvv"}.chars().collect(),
        Some(3) => indoc! {"rybryb"}.chars().collect(),
        Some(4) => indoc! {"vrvbvg"}.chars().collect(),
        Some(5) => indoc! {"roygbvroygbvroygbv"}.chars().collect(),
        Some(input) => {
            return io::Result::Err(io::Error::new(
                ErrorKind::NotFound,
                format!("Invalid input Some({})", input),
            ));
        }
    };
    io::Result::Ok(raw_vec.into_iter().map(|c| Color::from_char(c)).collect())
}
