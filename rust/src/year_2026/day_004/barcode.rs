use std::collections::HashSet;

use crate::year_2026::day_004::color::Color;

#[derive(Debug)]
pub struct Barcode {
    raw: Vec<Option<Color>>,
}

impl Barcode {
    pub fn from_string(s: String) -> Barcode {
        let raw: Vec<Option<Color>> = s
            .chars()
            .map(|c| {
                if c == '?' {
                    None
                } else {
                    Some(Color::from_char(c))
                }
            })
            .collect();

        Barcode { raw }
    }

    pub fn merge(&mut self, other: Barcode) {
        self.raw.extend(other.raw);
    }

    pub fn count_instructions(&self) -> usize {
        let available_colors = self
            .raw
            .iter()
            .filter_map(|c| match c {
                Some(printed) => Some(printed.clone()),
                None => None,
            })
            .collect::<Vec<Color>>();

        if available_colors.len() == 0 {
            return 1;
        }

        Barcode::print_all_barcodes(self.raw.clone(), available_colors)
            .into_iter()
            .map(|printed| Barcode::count_instructions_in_printed(printed))
            .min()
            .unwrap_or(0)
    }

    pub fn count_instructions_fast(&self) -> usize {
        let mut pattern_length = 1;

        while !self.count_instructions_with_pattern_length(pattern_length) {
            pattern_length += 1;
        }

        pattern_length
    }

    fn count_instructions_with_pattern_length(&self, pattern_length: usize) -> bool {
        let mut raw = self.raw.clone();
        let pattern: Vec<Option<Color>> = raw.drain(0..pattern_length).collect();

        pattern
            .iter()
            .enumerate()
            .all(|(index_in_pattern, color_in_pattern)| {
                let num_patterns_in_raw: usize = raw.len() / pattern.len();
                match color_in_pattern {
                    // When in the pattern we have a fixed color,
                    // we need to make sure it matches the barcode colors that use it.
                    // if in the barcode is None, we are ok with that too
                    Some(_) => (0..num_patterns_in_raw).all(|k| {
                        let index = index_in_pattern + k * pattern.len();
                        if index > raw.len()
                            || raw[index] == None
                            || raw[index] == *color_in_pattern
                        {
                            true
                        } else {
                            false
                        }
                    }),
                    // When in the pattern we have a None color,
                    // in the barcode, besides None's, we just admit a single type of color
                    None => {
                        let number_of_things_to_match = (0..num_patterns_in_raw)
                            .flat_map(|k| {
                                let index = index_in_pattern + k * pattern.len();
                                if index > raw.len() {
                                    None
                                } else {
                                    raw[index].clone()
                                }
                            })
                            .collect::<HashSet<_>>()
                            .len();
                        number_of_things_to_match <= 1
                    }
                }
            })
    }

    fn print_all_barcodes(
        raw: Vec<Option<Color>>,
        available_colors: Vec<Color>,
    ) -> Vec<Vec<Color>> {
        let mut index: usize = 0;
        let mut static_colors: Vec<Color> = Vec::new();
        while index < raw.len()
            && let Some(c) = &raw[index]
        {
            static_colors.push(c.clone());
            index += 1;
        }

        if index == raw.len() {
            return vec![static_colors];
        }

        let mut result: Vec<Vec<Color>> = Vec::new();

        for ac in available_colors.clone() {
            let mut new_raw = raw.clone();
            new_raw.drain(..index + 1);

            Barcode::print_all_barcodes(new_raw, available_colors.clone())
                .into_iter()
                .for_each(|tail| {
                    let mut new_barcode = static_colors.clone();
                    new_barcode.push(ac.clone());
                    new_barcode.extend(tail);
                    result.push(new_barcode);
                });
        }

        result
    }

    fn count_instructions_in_printed(printed: Vec<Color>) -> usize {
        let mut patern_size: usize = 1;
        let mut checked = false;

        while !checked {
            let mut index_in_vec = patern_size;
            let mut index_in_pattern = 0;

            while index_in_vec < printed.len() {
                if printed[index_in_vec] != printed[index_in_pattern] {
                    break;
                }
                index_in_vec += 1;
                index_in_pattern = (index_in_pattern + 1) % patern_size;
            }
            if index_in_vec == printed.len() {
                checked = true;
            } else {
                patern_size += 1;
            }
        }

        patern_size
    }
}
