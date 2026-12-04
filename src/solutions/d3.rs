use std::cmp::min;

use super::Solution;

pub struct Day;

impl Solution for Day {
    fn solve(&self, input: &[String]) {
        println!("Loaded {} lines", input.len());

        let n = input.len();
        let m = input[0].len();

        let mut positions: Vec<Vec<usize>> = vec![vec![]; n];
        (0..n).for_each(|ridx| {
            let row = input[ridx].as_bytes();
            (0..m).for_each(|cidx: usize| {
                if row[cidx] == b'#' {
                    positions[ridx].push(cidx);
                }
            });
        });

        // println!("{:?}", positions);
        part1(input, &positions, n, m);
    }
}

fn part1(input: &[String], positions: &[Vec<usize>], n: usize, m: usize) {
    let mx_size = min(n, m);
    let mut res = 0;

    // for each poss side len
    for r1 in 0..n {
        for &c1 in &positions[r1] {
            for dim in 1..mx_size {
                let r2 = r1 + dim;
                let c2 = c1 + dim;
                if r2 >= n || c2 >= m {
                    break;
                }
                if input[r1].as_bytes()[c2] == b'#'
                    && input[r1].as_bytes()[c1] == b'#'
                    && input[r2].as_bytes()[c1] == b'#'
                    && input[r2].as_bytes()[c2] == b'#'
                {
                    res += 1;
                }
            }
        }
    }

    println!("Part 1 result: {}", res);
}
