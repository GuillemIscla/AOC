use std::{collections::HashSet, println};

use parse::*;

use crate::year_2026::day_005::microwave_instruction::MicrowaveInstruction;

mod microwave_instruction;
mod parse;

#[allow(dead_code)]
pub fn part_1() {
    let microwave_instructions = parse(None);

    let mut phases: Vec<HashSet<usize>> = vec![HashSet::from([0])];

    (1..=3).for_each(|index| {
        let previous = &phases[index - 1];
        let mut current: HashSet<usize> = HashSet::new();
        previous.iter().for_each(|reachable| {
            microwave_instructions.iter().for_each(|mi| {
                let _ = current.insert(MicrowaveInstruction::compute(reachable, mi));
            });
        });
        phases.push(current);
    });

    let reachable_count: usize = phases
        .into_iter()
        .fold(HashSet::new(), |mut acc, new_set| {
            acc.extend(new_set);
            acc
        })
        .into_iter()
        .sum();

    println!("Part 1: {}", reachable_count);
}

#[allow(dead_code)]
pub fn part_2() {
    let microwave_instructions = parse(None);

    let mut inputs = HashSet::from([0 as usize]);
    let mut total_reachable: HashSet<usize> = HashSet::new();

    while inputs.len() > 0 {
        total_reachable.extend(inputs.clone());
        let mut next_inputs = HashSet::new();
        inputs.iter().for_each(|reachable| {
            microwave_instructions.iter().for_each(|mi| {
                let _ = next_inputs.insert(MicrowaveInstruction::compute(reachable, mi));
            });
        });

        inputs = &next_inputs - &total_reachable;
    }

    let reachable_count: usize = total_reachable.into_iter().sum();

    println!("Part 2: {}", reachable_count);
}
