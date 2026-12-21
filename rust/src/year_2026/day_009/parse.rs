use indoc::indoc;
use std::fs::File;
use std::io::{self, ErrorKind, Read};

use crate::year_2026::day_009::mainboard::Mainboard;

pub fn parse(sample: Option<i32>) -> Mainboard {
    parse_internal(sample).expect("Problems with parsing")
}

fn parse_internal(sample: Option<i32>) -> io::Result<Mainboard> {
    match sample {
        None => {
            let file_path = "inputs/year_2026/day_009.txt";
            let file: File = File::open(file_path)?;
            let mut s = String::new();
            io::BufReader::new(file).read_to_string(&mut s)?;
            Mainboard::from_str(&s)
        }

        Some(0) => {
            let input = indoc! {"...#..
                                       ......
                                       F...F.
                                       L..7..
                                       ......
                                       ...#.."};
            Mainboard::from_str(&input)
        }
        Some(1) => {
            let input = indoc! {"F-7
                                       |#|
                                       L-J"};
            Mainboard::from_str(&input)
        }
        Some(2) => {
            let input = indoc! {"..........
                                       .|.F..|...
                                       ..|....-..
                                       ...L.F-..J
                                       L...#...-.
                                       .....-...|
                                       ..7#L..|..
                                       |.........
                                       ..||..-.-.
                                       .........."};
            Mainboard::from_str(&input)
        }
        Some(3) => {
            let input = indoc! {"F7F-.....7
                                       |||F..|L..
                                       ..||FJL-..
                                       ...LJF-..J
                                       L..7#L..-7
                                       F..JF-.F7|
                                       |F7#L..|||
                                       |||F...JLJ
                                       ||||..---7
                                       LJLJL----J"};
            Mainboard::from_str(&input)
        }
        Some(4) => {
            let input = indoc! {".-7
                                       |#|
                                       L-J"};
            Mainboard::from_str(&input)
        }
        Some(5) => {
            let input = indoc! {"F7F-7F7F-7
                                       |||FJ||L7|
                                       ..||FJL-J|
                                       ...LJF---J
                                       L..7#L---7
                                       F..JF-7F7|
                                       |F7#L7||||
                                       |||F7|LJLJ
                                       |||||L---7
                                       LJLJL----J"};
            Mainboard::from_str(&input)
        }
        Some(input) => {
            return io::Result::Err(io::Error::new(
                ErrorKind::NotFound,
                format!("Invalid input Some({})", input),
            ));
        }
    }
}
