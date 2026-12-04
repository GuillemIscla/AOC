use crate::year_2026::day_004::barcode::Barcode;
use indoc::indoc;
use std::fs::File;
use std::io::{self, BufRead, ErrorKind};

pub fn parse(sample: Option<i32>) -> Vec<Barcode> {
    parse_internal(sample).expect("Problems with parsing")
}

fn parse_internal(sample: Option<i32>) -> io::Result<Vec<Barcode>> {
    match sample {
        None => {
            let file_path = "inputs/year_2026/day_004.txt";
            let file: File = File::open(file_path)?;
            io::BufReader::new(file)
                .lines()
                .map(|r| r.map(Barcode::from_string))
                .collect::<io::Result<Vec<Barcode>>>()
        }

        Some(0) => Ok(indoc! {"rgbrgbrgbr
                            ?rv
                            o??v???y
                            ??bg?v??
                            ??b?????
                            ???"}
        .split("\n")
        .map(|s| Barcode::from_string(s.to_owned()))
        .collect::<Vec<Barcode>>()),

        Some(1) => Ok(indoc! {"rro??
                                ?g
                                ?g???
                                ??r?????
                                ??g?
                                ??
                                yy?v?o
                                ???v
                                b?g??
                                ?y??v?or
                                ????r?o
                                ??
                                ?????
                                ?r??v?"}
        .split("\n")
        .map(|s| Barcode::from_string(s.to_owned()))
        .collect::<Vec<Barcode>>()),

        Some(input) => {
            return io::Result::Err(io::Error::new(
                ErrorKind::NotFound,
                format!("Invalid input Some({})", input),
            ));
        }
    }
}
