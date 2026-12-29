use core::panic;
use itertools::Itertools;
use std::cmp::Ordering;
use std::{
    io::{self, ErrorKind},
    sync::LazyLock,
};

use regex::Regex;

#[derive(Debug, Clone)]

pub struct Condition {
    is_greater: bool,
    compare_value: i64,
}

impl Condition {
    fn fulfills(&self, input: &i64) -> bool {
        if self.is_greater {
            *input > self.compare_value
        } else {
            *input < self.compare_value
        }
    }
}

#[derive(Debug, Clone)]
pub struct ProgramInstruction {
    value: i64,
    acc_is_plus: bool,
    condition: Option<Condition>,
}

#[derive(Clone, Debug)]
pub struct SolutionLine {
    line: Vec<Segment>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SegmentBound {
    MinusInfinite,
    Regular { int: i64 },
    PlusInfinite,
}

#[derive(Clone, Debug)]
pub struct Segment {
    pub lower: SegmentBound,
    pub upper: SegmentBound,
    pub solutions: u64,
}

impl SegmentBound {
    fn shift(self, shift: i64) -> SegmentBound {
        match self {
            SegmentBound::Regular { int } => SegmentBound::Regular { int: int + shift },
            _ => self,
        }
    }
    fn flip(self) -> SegmentBound {
        match self {
            SegmentBound::MinusInfinite => SegmentBound::PlusInfinite,
            SegmentBound::PlusInfinite => SegmentBound::MinusInfinite,
            SegmentBound::Regular { int } => SegmentBound::Regular { int: -int },
        }
    }
}

impl Ord for SegmentBound {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            _ if *self == *other => Ordering::Equal,
            (SegmentBound::MinusInfinite, _) => Ordering::Less,
            (_, SegmentBound::PlusInfinite) => Ordering::Less,
            (SegmentBound::PlusInfinite, _) => Ordering::Greater,
            (_, SegmentBound::MinusInfinite) => Ordering::Greater,
            (SegmentBound::Regular { int }, SegmentBound::Regular { int: other_int }) => {
                int.cmp(other_int)
            }
        }
    }
}

impl PartialOrd for SegmentBound {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Segment {
    fn contains(&self, i: i64) -> bool {
        let lower_cond = match self.lower {
            SegmentBound::MinusInfinite => true,
            SegmentBound::PlusInfinite => panic!("Lower bound is PlusInfinite"),
            SegmentBound::Regular { int } => i >= int,
        };

        let upper_cond = match self.upper {
            SegmentBound::MinusInfinite => panic!("Lower bound is MinusInfinite"),
            SegmentBound::PlusInfinite => true,
            SegmentBound::Regular { int } => i <= int,
        };

        lower_cond && upper_cond
    }

    fn flip(self) -> Segment {
        Segment {
            lower: self.upper.flip(),
            upper: self.lower.flip(),
            solutions: self.solutions,
        }
    }

    fn shift(self, shift: i64) -> Segment {
        Segment {
            lower: self.lower.shift(shift),
            upper: self.upper.shift(shift),
            solutions: self.solutions,
        }
    }
}

impl SolutionLine {
    pub fn new() -> SolutionLine {
        let line = vec![Segment {
            lower: SegmentBound::MinusInfinite,
            upper: SegmentBound::PlusInfinite,
            solutions: 1,
        }];

        SolutionLine { line }
    }

    fn transform(
        self,
        flip: bool,
        shift: i64,
        restrict: Option<(SegmentBound, SegmentBound)>,
    ) -> SolutionLine {
        // println!(
        //     "In transform: self: {self:?}, flip: {flip}, shift: {shift}, restrict: {restrict:?}"
        // );
        let mut restricted_line = match restrict.clone() {
            Some((lower, upper)) => {
                if lower == SegmentBound::MinusInfinite
                    && let SegmentBound::Regular { int: upper_int } = upper
                {
                    let position = self
                        .line
                        .iter()
                        .position(|segment| segment.contains(upper_int))
                        .expect(&format!(""));

                    let mut last_position: Segment = self.line[position].clone();
                    last_position.lower = SegmentBound::Regular { int: upper_int + 1 };

                    let mut line = self.line.clone();
                    line.drain(0..=position);
                    if last_position.lower <= last_position.upper {
                        line.push(last_position);
                    }
                    line.insert(
                        0,
                        Segment {
                            lower: SegmentBound::MinusInfinite,
                            upper: SegmentBound::Regular { int: upper_int },
                            solutions: 0,
                        },
                    );
                    line
                } else if let SegmentBound::Regular { int: lower_int } = lower
                    && upper == SegmentBound::PlusInfinite
                {
                    let position = self
                        .line
                        .iter()
                        .position(|segment| segment.contains(lower_int))
                        .expect(&format!(""));

                    let mut last_position: Segment = self.line[position].clone();
                    last_position.upper = SegmentBound::Regular { int: lower_int - 1 };

                    let mut line = self.line.clone();
                    line.drain(position..);
                    if last_position.lower <= last_position.upper {
                        line.push(last_position);
                    }
                    line.push(Segment {
                        lower: SegmentBound::Regular { int: lower_int },
                        upper: SegmentBound::PlusInfinite,
                        solutions: 0,
                    });
                    line
                } else {
                    panic!(
                        "We got this segment to restrict '{restrict:?}' but exactly one bound should be infinite"
                    )
                }
            }
            None => self.line,
        };

        restricted_line.sort_by_key(|segment| segment.lower.clone());

        if flip {
            let mut aux = Vec::new();
            restricted_line
                .into_iter()
                .rev()
                .for_each(|segment| aux.push(segment.flip()));
            restricted_line = aux;
        }

        if shift != 0 {
            restricted_line = restricted_line
                .iter()
                .map(|segment| segment.clone().shift(shift))
                .collect();
        }

        SolutionLine {
            line: restricted_line,
        }
    }

    fn add(self, other: SolutionLine) -> SolutionLine {
        let mut i = 0;
        let mut j = 0;
        let mut where_are_we = SegmentBound::MinusInfinite;

        let mut line = Vec::new();

        // You can call me: "infinite loop that finishes"
        while where_are_we < SegmentBound::PlusInfinite {
            let new_upper = std::cmp::min(&self.line[i].upper, &other.line[j].upper).clone();
            line.push(Segment {
                lower: where_are_we.clone(),
                upper: new_upper.clone(),
                solutions: self.line[i].solutions + other.line[j].solutions,
            });
            if self.line[i].upper == new_upper {
                i += 1;
            }
            if other.line[j].upper == new_upper {
                j += 1;
            }
            where_are_we = new_upper.shift(1);
        }

        SolutionLine { line }
    }

    pub fn get_solution(&self, target: i64) -> u64 {
        self.line.iter().find_map(|segment| {
            if segment.contains(target) {
                Some(segment.solutions)
            } else {
                None
            }
        }).expect(&format!("Solution line does not contain the value '{target}' and should contain all integers"))
    }
}

static PLUS_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"acc = acc \+ ([\-,0-9]+)(.*)").unwrap());

static MINUS_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"acc = ([\-,0-9]+) - acc(.*)").unwrap());

static CONDITION_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r" if acc (<|>) ([\-,0-9]+)").unwrap());

impl ProgramInstruction {
    pub fn from_str(s: &str) -> io::Result<ProgramInstruction> {
        if let Some(caps) = PLUS_REGEX.captures(s) {
            let value = caps[1]
                .parse::<i64>()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            let condition_raw = &caps[2];
            let condition = if let Some(caps) = CONDITION_REGEX.captures(condition_raw) {
                let is_greater = &caps[1] == ">";
                let compare_value = caps[2]
                    .parse::<i64>()
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                Some(Condition {
                    is_greater,
                    compare_value,
                })
            } else {
                None
            };
            let acc_is_plus = true;
            return Ok(ProgramInstruction {
                value,
                acc_is_plus,
                condition,
            });
        }
        if let Some(caps) = MINUS_REGEX.captures(s) {
            let value = caps[1]
                .parse::<i64>()
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
            let condition_raw = &caps[2];
            let condition = if let Some(caps) = CONDITION_REGEX.captures(condition_raw) {
                let is_greater = &caps[1] == ">";
                let compare_value = caps[2]
                    .parse::<i64>()
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                Some(Condition {
                    is_greater,
                    compare_value,
                })
            } else {
                None
            };
            let acc_is_plus = false;
            return Ok(ProgramInstruction {
                value,
                acc_is_plus,
                condition,
            });
        } else {
            return io::Result::Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("Invalid input to build a MicrowaveInstruction {}", s),
            ));
        }
    }

    pub fn compute(&self, acc: i64) -> i64 {
        let ProgramInstruction {
            value,
            acc_is_plus,
            condition,
        } = self;

        let fulfills = condition.as_ref().map(|c| c.fulfills(&acc)).unwrap_or(true);

        if *acc_is_plus {
            if fulfills { value + acc } else { acc }
        } else {
            if fulfills { value - acc } else { acc }
        }
    }

    pub fn transform(self, solution_line: SolutionLine) -> SolutionLine {
        match self.condition {
            Some(Condition {
                is_greater,
                compare_value,
            }) => {
                // 1 is when the condition is not fulfilled. 2 is when the condition is fulfilled
                let (restrict_1, restrict_2) = if is_greater {
                    (
                        Some((
                            SegmentBound::Regular {
                                int: compare_value + 1,
                            },
                            SegmentBound::PlusInfinite,
                        )),
                        Some((
                            SegmentBound::MinusInfinite,
                            SegmentBound::Regular { int: compare_value },
                        )),
                    )
                } else {
                    (
                        Some((
                            SegmentBound::MinusInfinite,
                            SegmentBound::Regular {
                                int: compare_value - 1,
                            },
                        )),
                        Some((
                            SegmentBound::Regular { int: compare_value },
                            SegmentBound::PlusInfinite,
                        )),
                    )
                };
                let solution_line_1 = solution_line.clone().transform(false, 0, restrict_1);
                let solution_line_2 =
                    solution_line.transform(!self.acc_is_plus, self.value, restrict_2);

                solution_line_1.add(solution_line_2)
            }
            None => solution_line.transform(!self.acc_is_plus, self.value, None),
        }
    }

    //Slow function to solve the problem but useful for debugging
    #[allow(dead_code)]
    pub fn process_un_compute_slow(program_instructions: Vec<ProgramInstruction>, acc: i64) -> i64 {
        match program_instructions.split_last() {
            Some((last, rest)) => last
                .un_compute(acc)
                .into_iter()
                .map(|sub_result| {
                    ProgramInstruction::process_un_compute_slow(rest.to_vec(), sub_result)
                })
                .sum(),
            None => 1,
        }
    }

    //Slow function to solve the problem but useful for debugging
    #[allow(dead_code)]
    pub fn un_compute(&self, acc: i64) -> Vec<i64> {
        let ProgramInstruction {
            value,
            acc_is_plus,
            condition,
        } = self;

        match condition {
            None if *acc_is_plus => vec![acc - value],

            Some(condition) if *acc_is_plus => {
                let condition_fulfilled: Option<i64> =
                    (condition.fulfills(&(acc - value))).then_some(acc - value);
                let condition_not_fulfilled: Option<i64> =
                    (!condition.fulfills(&(acc))).then_some(acc);

                vec![condition_fulfilled, condition_not_fulfilled]
                    .into_iter()
                    .flatten()
                    .unique()
                    .collect()
            }
            None => vec![value - acc],
            Some(condition) => {
                let condition_fulfilled: Option<i64> =
                    (condition.fulfills(&(value - acc))).then_some(value - acc);
                let condition_not_fulfilled: Option<i64> =
                    (!condition.fulfills(&(acc))).then_some(acc);

                vec![condition_fulfilled, condition_not_fulfilled]
                    .into_iter()
                    .flatten()
                    .unique()
                    .collect()
            }
        }
    }
}
