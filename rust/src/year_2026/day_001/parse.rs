use indoc::indoc;
use std::fs::File;
use std::io::{self, BufRead};

pub fn parse(sample: bool) -> Vec<i32> {
    parse_internal(sample).expect("Problems with parsing")
}

fn parse_internal(sample: bool) -> io::Result<Vec<i32>> {
    if !sample {
        let file_path = "inputs/year_2026/day_001.txt";
        let file: File = File::open(file_path)?;
        io::BufReader::new(file)
            .lines()
            .map(|line| {
                line?
                    .parse()
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
            })
            .collect::<io::Result<Vec<i32>>>()
    } else {
        indoc! {"57
                57
                55
                57
                76
                78
                57
                45
                43
                78
                43
                76
                43
                78
                57
                45
                57
                76
                43
                43
                76"}
        .trim_start()
        .split("\n")
        .map(|line| {
            line.parse()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
        })
        .collect::<io::Result<Vec<i32>>>()
    }
}
