use crate::year_2026::day_011::program_instruction::SolutionLine;
use parse::*;

mod parse;
mod program_instruction;

#[allow(dead_code)]
pub fn part_1() {
    let program_instructions = parse(None);

    let result = program_instructions
        .into_iter()
        .fold(2026, |acc, program_instruction| {
            program_instruction.compute(acc)
        });

    println!("Part 1: {}", result);
}

#[allow(dead_code)]
pub fn part_2() {
    let program_instructions = parse(None);

    // I rely on building a map for all integers which tells how many solutions will I get for each integer.
    // Due to the data structure I've chosen, it is possible to actually map all integers (up to the natural limitations of working with i64).
    // Uncomputing the actual input that leads to those solutions is quite costly, I am afraid.
    //
    // You start with a line that is all 1's:
    //
    // -infinte....................+infinte
    // 111111111111111111111111111111111111
    //
    // This is because if you want to get a given number, say 42:
    // You input 42, no instructions are computed and you output 42, also is the only possibility for you to get that same result.
    //
    // Now you need to combine the instructions:
    // Sample: If, for a given batch of instructions, you have a solution line like this (again, we lost track of the actual inputs for that solutions at this point):
    //            11111111222222
    // -infinte...23456789012345...+infinte
    // 222222222222211111000000000000000000
    //
    // Means that you have:
    // 2 solutions for -200000000000
    // 2 solutions for 13
    // 1 solution for 14
    // 1 solution for 18
    // 0 solutions for 19
    // 0 solutions for 200000000000
    // Then, let's say that after that you get the instruction acc = acc - +10. Then you get this solution line for the updated batch:
    //                    111111
    // -infinte...23456789012345...+infinte
    // 222222222222211111000000000000000000
    //
    // Since for example:
    // You have 2 solutions for 3 (the same two solutions that were giving you 13, now they give you 3)
    //
    // If you get an instruction like acc = 10 - acc if acc < 0
    // You need to play with two functions:
    // 1) acc = acc if acc >= 0
    // 2) acc = 10 - acc if acc < 0
    // For each one you need to:
    // - Disregard the solutions that are not in the domain. Here you say, that you cannot get any result by computing the values outside the domain.
    // - Modify the line by flipping it (if you get -acc in the body of the function)
    // - Shifting the line (by the number that is in the body of the function, in the second function is 10)
    //
    // Afterwards you add the two lines together.
    //
    // In this sample:
    // If previous to the instruction: acc = 10 - acc if acc < 0, you have:
    // 50 solutions for 20
    // 50 solutions for -10
    // ---> Then you get 100 solutions for 20
    // 50 solutions that got you 20 get computed by 1) and still give you 20
    // 50 solutions that got you -10 get computed by 2) and now give you 20. We calculate that by flipping and shifing: -10 * (-1) + 10 = 20

    let solution_line = program_instructions
        .clone()
        .into_iter()
        .fold(SolutionLine::new(), |solution_line, program_instruction| {
            program_instruction.transform(solution_line)
        });

    let result = solution_line.get_solution(2026);

    println!("Part 2: {}", result);
}
