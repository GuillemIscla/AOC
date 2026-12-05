use regex::Regex;
use std::io::{self, ErrorKind};

#[derive(Debug)]
pub enum MicrowaveInstruction {
    Append(u8),
    Mult(u8),
    Div(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

impl MicrowaveInstruction {
    pub fn from_str(s: String) -> io::Result<MicrowaveInstruction> {
        let append_regex = Regex::new(r"\[(\d)\]").unwrap();
        let mult_regex = Regex::new(r"\[\*(\d)\]").unwrap();
        let div_regex = Regex::new(r"\[\/(\d)\]").unwrap();
        let replace_regex = Regex::new(r"\[(\d)\->(\d)\]").unwrap();
        let octal_regex = Regex::new(r"\[oct\]").unwrap();
        let backspace_regex = Regex::new(r"\[bksp\]").unwrap();

        if let Some(caps) = append_regex.captures(&s) {
            let a = caps[1].parse::<u8>().unwrap();
            return Ok(MicrowaveInstruction::Append(a));
        } else if let Some(caps) = mult_regex.captures(&s) {
            let a = caps[1].parse::<u8>().unwrap();
            return Ok(MicrowaveInstruction::Mult(a));
        } else if let Some(caps) = div_regex.captures(&s) {
            let a = caps[1].parse::<u8>().unwrap();
            return Ok(MicrowaveInstruction::Div(a));
        } else if let Some(caps) = replace_regex.captures(&s) {
            let a = caps[1].parse::<u8>().unwrap();
            let b = caps[2].parse::<u8>().unwrap();
            return Ok(MicrowaveInstruction::Replace(a, b));
        } else if let Some(_) = octal_regex.find(&s) {
            return Ok(MicrowaveInstruction::Octal);
        } else if let Some(_) = backspace_regex.captures(&s) {
            return Ok(MicrowaveInstruction::Backspace);
        }

        return io::Result::Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("Invalid input to build a MicrowaveInstruction {}", s),
        ));
    }

    pub fn compute(input: &usize, microwave_instruction: &MicrowaveInstruction) -> usize {
        let preliminary_result = match microwave_instruction {
            MicrowaveInstruction::Append(a) => {
                let mut vec = MicrowaveInstruction::to_vec(input.clone());
                vec.push(*a);
                MicrowaveInstruction::from_vec(vec)
            }
            MicrowaveInstruction::Mult(a) => input.clone() * usize::from(*a),
            MicrowaveInstruction::Div(a) => input.clone() / usize::from(*a),
            MicrowaveInstruction::Replace(a, b) => {
                let vec = MicrowaveInstruction::to_vec(input.clone());
                MicrowaveInstruction::from_vec(
                    vec.into_iter()
                        .map(|digit| if digit == *a { *b } else { digit })
                        .collect(),
                )
            }
            MicrowaveInstruction::Octal => {
                let mut vec = Vec::new();
                let mut digits = *input;
                while digits > 0 {
                    let oct = u8::try_from(digits % 8).unwrap();
                    vec.push(oct);
                    digits /= 8;
                }
                vec.reverse();
                MicrowaveInstruction::from_vec(vec)
            }
            MicrowaveInstruction::Backspace => input / 10,
        };
        if preliminary_result >= 10000 {
            return *input;
        } else {
            return preliminary_result;
        }
    }

    fn to_vec(raw: usize) -> Vec<u8> {
        if raw == 0 {
            return vec![0];
        }
        let mut vec = Vec::new();
        let mut digits = raw;
        while digits > 0 {
            let digit = u8::try_from(digits % 10).unwrap();
            vec.push(digit);
            digits /= 10;
        }
        vec.reverse();
        vec
    }

    fn from_vec(raw: Vec<u8>) -> usize {
        let mut result: usize = 0;
        let mut index = 0;
        while index < raw.len() {
            result *= 10;
            result += usize::from(raw[index]);
            index += 1;
        }
        result
    }
}
