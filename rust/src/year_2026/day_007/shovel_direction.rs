use regex::Regex;
use std::collections::HashMap;
use std::io::{self, ErrorKind};
use std::sync::LazyLock;

#[derive(Debug, Clone)]
pub enum ShovelDirection {
    At {
        what: String,
        x: i32,
        y: i32,
    },
    From {
        what: String,
        x: i32,
        y: i32,
        reference: String,
    },
    Between {
        what: String,
        reference_1: String,
        reference_2: String,
    },
}

static AT_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\w+) is at ([0-9]+),([0-9]+)").unwrap());

static FROM_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\w+) is ([+-]?[0-9]+),([+-]?[0-9]+) from (\w+)").unwrap());

static BETWEEN_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(\w+) is between (\w+) and (\w+)").unwrap());

impl ShovelDirection {
    pub fn from_str(s: String) -> io::Result<ShovelDirection> {
        if let Some(caps) = AT_REGEX.captures(&s) {
            let what = caps[1].to_owned();
            let x = caps[2]
                .parse::<i32>()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            let y = caps[3]
                .parse::<i32>()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            return Ok(ShovelDirection::At { what, x, y });
        } else if let Some(caps) = FROM_REGEX.captures(&s) {
            let what = caps[1].to_owned();
            let x = caps[2]
                .parse::<i32>()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            let y = caps[3]
                .parse::<i32>()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            let reference = caps[4].to_owned();
            return Ok(ShovelDirection::From {
                what,
                x,
                y,
                reference,
            });
        } else if let Some(caps) = BETWEEN_REGEX.captures(&s) {
            let what = caps[1].to_owned();
            let reference_1 = caps[2].to_owned();
            let reference_2 = caps[3].to_owned();
            return Ok(ShovelDirection::Between {
                what,
                reference_1,
                reference_2,
            });
        } else {
            return io::Result::Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Invalid input to build a MicrowaveInstruction {}", s),
            ));
        }
    }

    pub fn get_place_direction(&self) -> String {
        match self {
            ShovelDirection::At { what, x: _, y: _ } => what.clone(),
            ShovelDirection::From {
                what,
                x: _,
                y: _,
                reference: _,
            } => what.clone(),
            ShovelDirection::Between {
                what,
                reference_1: _,
                reference_2: _,
            } => what.clone(),
        }
    }

    pub fn find_place(
        what: String,
        shovel_directions: &Vec<ShovelDirection>,
        cache: &mut HashMap<String, (i32, i32)>,
    ) -> (i32, i32) {
        let cached = cache.get(&what);

        match cached {
            Some(place) => place.clone(),
            None => {
                let direction = shovel_directions
                    .iter()
                    .find(|shovel_direction| shovel_direction.get_place_direction() == what)
                    .expect(&format!("Don't know the direction of '{}'", what));

                match direction {
                    ShovelDirection::At { what: _, x, y } => {
                        cache.insert(what.to_owned(), (x.clone(), y.clone()));
                        (x.clone(), y.clone())
                    }
                    ShovelDirection::From {
                        what: _,
                        x,
                        y,
                        reference,
                    } => {
                        let reference_place = ShovelDirection::find_place(
                            reference.to_owned(),
                            shovel_directions,
                            cache,
                        );
                        cache.insert(reference.to_owned(), reference_place);
                        (reference_place.0 + x, reference_place.1 + y)
                    }
                    ShovelDirection::Between {
                        what: _,
                        reference_1,
                        reference_2,
                    } => {
                        let reference_1_place = ShovelDirection::find_place(
                            reference_1.to_owned(),
                            shovel_directions,
                            cache,
                        );
                        cache.insert(reference_1.to_owned(), reference_1_place);
                        let reference_2_place = ShovelDirection::find_place(
                            reference_2.to_owned(),
                            shovel_directions,
                            cache,
                        );
                        cache.insert(reference_2.to_owned(), reference_2_place);
                        (
                            (reference_1_place.0 + reference_2_place.0) / 2,
                            (reference_1_place.1 + reference_2_place.1) / 2,
                        )
                    }
                }
            }
        }
    }

    /**
     * If you have these values
     * Between {a, x, b}
     * Between {a, y, b} (or alternatively Between {b, y, a} )
     *
     * You can conclude that x = y
     *
     * Other similar combinations also work
     *
     */
    pub fn add_two_betweens(shovel_directions: &Vec<ShovelDirection>) -> Vec<ShovelDirection> {
        let first_between_vec = shovel_directions
            .iter()
            .filter(|from| match from {
                ShovelDirection::Between {
                    what: _,
                    reference_1: _,
                    reference_2: _,
                } => true,
                _ => false,
            })
            .collect::<Vec<&ShovelDirection>>();

        first_between_vec
            .iter()
            .filter_map(|&first_between| {
                shovel_directions.iter().find_map(|second_between| {
                    match (first_between, second_between) {
                        (
                            ShovelDirection::Between {
                                what,
                                reference_1,
                                reference_2,
                            },
                            ShovelDirection::Between {
                                what: other_what,
                                reference_1: other_reference_1,
                                reference_2: other_reference_2,
                            },
                        ) => {
                            if ((reference_1 == other_reference_1
                                && reference_2 == other_reference_2)
                                || (reference_1 == other_reference_2
                                    && reference_2 == other_reference_1))
                                && what != other_what
                            {
                                Some(ShovelDirection::From {
                                    what: what.clone(),
                                    x: 0,
                                    y: 0,
                                    reference: other_what.clone(),
                                })
                            } else if what == other_what
                                && reference_1 == other_reference_1
                                && reference_2 != other_reference_2
                            {
                                Some(ShovelDirection::From {
                                    what: reference_2.clone(),
                                    x: 0,
                                    y: 0,
                                    reference: other_reference_2.clone(),
                                })
                            } else if what == other_what
                                && reference_1 == other_reference_2
                                && reference_2 != other_reference_1
                            {
                                Some(ShovelDirection::From {
                                    what: reference_2.clone(),
                                    x: 0,
                                    y: 0,
                                    reference: other_reference_1.clone(),
                                })
                            } else if what == other_what
                                && reference_2 == other_reference_2
                                && reference_1 != other_reference_1
                            {
                                Some(ShovelDirection::From {
                                    what: reference_1.clone(),
                                    x: 0,
                                    y: 0,
                                    reference: other_reference_1.clone(),
                                })
                            } else if what == other_what
                                && reference_2 == other_reference_1
                                && reference_1 != other_reference_1
                            {
                                Some(ShovelDirection::From {
                                    what: reference_1.clone(),
                                    x: 0,
                                    y: 0,
                                    reference: other_reference_2.clone(),
                                })
                            } else {
                                None
                            }
                        }
                        _ => None,
                    }
                })
            })
            .collect::<Vec<ShovelDirection>>()
    }

    /**
     * If you have these values:
     * Between {a, x, y}
     * Between {b, z, w}
     * From {z, c, x}
     * From {y, -c, w}
     *
     * Then we can conclude b = a + c
     *
     * Visually would be like this:
     *
     *  z----b----w
     *  ^         |
     *  | c       | -c
     *  |         ⌄
     *  x----a----y
     *
     */

    pub fn add_magic_four(shovel_directions: &Vec<ShovelDirection>) -> Vec<ShovelDirection> {
        let first_from_vec = shovel_directions
            .iter()
            .filter(|from| match from {
                ShovelDirection::From {
                    what: _,
                    x: _,
                    y: _,
                    reference: _,
                } => true,
                _ => false,
            })
            .collect::<Vec<&ShovelDirection>>();

        first_from_vec
            .iter()
            .filter_map(|&first_from| {
                shovel_directions
                    .iter()
                    .find_map(|second_from| match (first_from, second_from) {
                        (
                            ShovelDirection::From {
                                what: from_what,
                                x,
                                y,
                                reference: from_reference,
                            },
                            ShovelDirection::From {
                                what: other_from_what,
                                x: other_x,
                                y: other_y,
                                reference: other_from_reference,
                            },
                        ) if *x == -*other_x && *y == -*other_y && *x > 0 => {
                            let first_between: Option<String> =
                                shovel_directions.iter().find_map(|shovel_direction| {
                                    match shovel_direction {
                                        ShovelDirection::Between {
                                            what,
                                            reference_1,
                                            reference_2,
                                        } if (*reference_1 == *from_reference
                                            && *reference_2 == *other_from_what)
                                            || (*reference_1 == *other_from_what
                                                && *reference_2 == *from_reference) =>
                                        {
                                            Some(what.clone())
                                        }
                                        _ => None,
                                    }
                                });
                            let second_between: Option<String> =
                                shovel_directions.iter().find_map(|shovel_direction| {
                                    match shovel_direction {
                                        ShovelDirection::Between {
                                            what,
                                            reference_1,
                                            reference_2,
                                        } if (*reference_1 == *from_what
                                            && *reference_2 == *other_from_reference)
                                            || (*reference_1 == *other_from_reference
                                                && *reference_2 == *from_what) =>
                                        {
                                            Some(what.clone())
                                        }
                                        _ => None,
                                    }
                                });
                            match (first_between, second_between) {
                                (Some(first_between_defined), Some(second_between_defined)) => {
                                    Some(ShovelDirection::From {
                                        what: second_between_defined,
                                        x: *x,
                                        y: *y,
                                        reference: first_between_defined,
                                    })
                                }
                                _ => None,
                            }
                        }
                        _ => None,
                    })
            })
            .collect::<Vec<ShovelDirection>>()
    }

    pub fn train_cache(shovel_directions: &Vec<ShovelDirection>) -> HashMap<String, (i32, i32)> {
        let mut shovel_directions_with_flag = shovel_directions
            .into_iter()
            .map(|shovel_direction| (shovel_direction.clone(), false))
            .collect::<Vec<(ShovelDirection, bool)>>();

        let mut cache: HashMap<String, (i32, i32)> = HashMap::new();

        let mut new_information: bool = true;

        while new_information {
            let previous_info = cache.len();
            shovel_directions_with_flag
                .iter_mut()
                .for_each(|(shovel_direction, cached)| match shovel_direction {
                    ShovelDirection::At { what, x, y } => {
                        cache.insert(what.to_owned(), (x.clone(), y.clone()));
                        *cached = true;
                    }
                    ShovelDirection::From {
                        what,
                        x,
                        y,
                        reference,
                    } => match (cache.get(what), cache.get(reference)) {
                        (Some(what_place), _) => {
                            let reference_place = (what_place.0 - *x, what_place.1 - *y);
                            cache.insert(reference.to_owned(), reference_place);
                            *cached = true;
                        }
                        (_, Some(reference_place)) => {
                            let what_place = (reference_place.0 + *x, reference_place.1 + *y);
                            cache.insert(what.to_owned(), what_place);
                            *cached = true;
                        }
                        _ => (),
                    },
                    ShovelDirection::Between {
                        what,
                        reference_1,
                        reference_2,
                    } => match (
                        cache.get(what),
                        cache.get(reference_1),
                        cache.get(reference_2),
                    ) {
                        (Some(what_place), Some(reference_1_place), _) => {
                            let reference_2_place = (
                                (2 * what_place.0) - reference_1_place.0,
                                (2 * what_place.1) - reference_1_place.1,
                            );
                            cache.insert(reference_2.to_owned(), reference_2_place);
                            *cached = true;
                        }
                        (Some(what_place), _, Some(reference_2_place)) => {
                            let reference_1_place = (
                                (2 * what_place.0) - reference_2_place.0,
                                (2 * what_place.1) - reference_2_place.1,
                            );
                            cache.insert(reference_1.to_owned(), reference_1_place);
                            *cached = true;
                        }
                        (_, Some(reference_1_place), Some(reference_2_place)) => {
                            let what_place = (
                                (reference_1_place.0 + reference_2_place.0) / 2,
                                (reference_1_place.1 + reference_2_place.1) / 2,
                            );
                            cache.insert(what.to_owned(), what_place);
                            *cached = true;
                        }
                        _ => (),
                    },
                });

            shovel_directions_with_flag = shovel_directions_with_flag
                .into_iter()
                .filter(|(_, cached)| !cached)
                .collect();
            new_information = cache.len() != previous_info;
        }

        // print_equations(shovel_directions_with_flag, &mut cache);

        cache
    }
}
