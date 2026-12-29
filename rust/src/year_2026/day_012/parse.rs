use indoc::indoc;
use std::fs::File;
use std::io::{self, ErrorKind, Read};

use crate::year_2026::day_012::room_schematic::RoomSchematic;

pub fn parse(sample: Option<i32>) -> RoomSchematic {
    parse_internal(sample).expect("Problems with parsing")
}

fn parse_internal(sample: Option<i32>) -> io::Result<RoomSchematic> {
    match sample {
        None => {
            let file_path = "inputs/year_2026/day_012.txt";
            let file: File = File::open(file_path)?;
            let mut s = String::new();
            io::BufReader::new(file).read_to_string(&mut s)?;
            RoomSchematic::from_str(&s)
        }

        Some(0) => {
            let input = indoc! {r#"Room "T":

                                        92tt9
                                        2929t
                                        TTt2T
                                        ttt29
                                        99t9t

                                        ##.##
                                        ##..#
                                        ..#..
                                        #...#
                                        ##.##


                                        Room "t":

                                        t9tt9
                                        9t2tt
                                        t9t9t
                                        tt22t
                                        9tt29

                                        ##.##
                                        ##..#
                                        ..#..
                                        #..##
                                        ##.##


                                        Room "9":

                                        92229
                                        ttt9t
                                        t2ttt
                                        t9t29
                                        9tt9t

                                        ##.##
                                        ###.#
                                        ..#..
                                        #.###
                                        ##.##


                                        Room "2":

                                        92299
                                        222t2
                                        222t2
                                        9t222
                                        29229

                                        ##.##
                                        #..##
                                        ..#..
                                        ##..#
                                        ##.##"#};
            RoomSchematic::from_str(input)
        }
        Some(input) => {
            return io::Result::Err(io::Error::new(
                ErrorKind::NotFound,
                format!("Invalid input Some({})", input),
            ));
        }
    }
}
