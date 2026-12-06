use std::collections::HashSet;

use super::Solution;

pub struct Day;

impl Solution for Day {
    fn solve(&self, input: &[String]) {
        println!("Loaded {} lines", input.len());

        let instructions: Vec<&str> = input
            .iter()
            .flat_map(|line| line.split_whitespace())
            .collect();

        println!("{:?}", instructions);
        part1(&instructions);
        part2(&instructions);
    }
}

fn replace_digs(num: i32, from: char, to: char) -> i32 {
    let digs = num.to_string();
    let mut replaced = String::new();

    for c in digs.chars() {
        if c == from {
            replaced.push(to);
        } else {
            replaced.push(c);
        }
    }

    replaced.parse().unwrap()
}

fn execute_instructions(num: i32, instruction: &str) -> i32 {
    let mut res = num;
    match instruction {
        "[4]" => {
            if res == 0 {
                res = 4;
            } else {
                res = res * 10 + 4;
            }
        }
        "[7]" => {
            if res == 0 {
                res = 7;
            } else {
                res = res * 10 + 7;
            }
        }
        "[*6]" => {
            res *= 6;
        }
        "[*9]" => {
            res *= 9;
        }
        "[/2]" => {
            res /= 2;
        }
        "[1->9]" => {
            res = replace_digs(res, '1', '9');
        }
        "[0->9]" => {
            res = replace_digs(res, '0', '9');
        }
        "[bksp]" => {
            res /= 10;
        }
        "[oct]" => {
            let octal = format!("{:o}", res);
            res = octal.parse().unwrap();
        }
        _ => panic!("Invalid instruction"),
    }

    res
}

fn part1(instructions: &[&str]) {
    let mut distincts: HashSet<i32> = HashSet::new();
    distincts.insert(0); // zero presses

    for _ in 0..3 {
        let curr: Vec<i32> = distincts.iter().copied().collect();
        for num in curr {
            for instruction in instructions {
                let res = execute_instructions(num, instruction);
                distincts.insert(res);
            }
        }
        println!("{:#?}", distincts);
    }

    let res = distincts.iter().sum::<i32>();
    println!("Part1 result: {}", res);
}

fn part2(instructions: &[&str]) {
    let mut distincts: HashSet<i32> = HashSet::new();
    distincts.insert(0); // zero presses

    loop {
        let curr: Vec<i32> = distincts.iter().copied().collect();
        for &num in &curr {
            for instruction in instructions {
                let res = execute_instructions(num, instruction);

                // A button that would exceed four digits does nothing.
                if res > 9999 {
                    continue;
                }

                distincts.insert(res);
            }
        }

        if curr.len() == distincts.len() {
            break;
        }
    }

    let res: i64 = distincts.iter().map(|&num| num as i64).sum();
    println!("Part2 result: {}", res);
}
