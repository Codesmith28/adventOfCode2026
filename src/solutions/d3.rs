use std::cmp::min;

use super::Solution;

pub struct Day;

impl Solution for Day {
    fn solve(&self, input: &[String]) {
        println!("Loaded {} lines", input.len());

        let n = input.len();
        let m = input[0].len();

        let mut positions: Vec<Vec<usize>> = vec![vec![]; n];
        (0..n).for_each(|ridx|{
            let row = input[ridx].as_bytes();
            (0..m).for_each(|cidx: usize| {
                if row[cidx] == b'#' {
                    positions[ridx].push(cidx);
                }
            });
        });

        // println!("{:?}", positions);

        let mx_size = min(n, m);
        let mut res = 0;

        // for each poss side len
        for dim in 1..=mx_size{
            for ridx in 0..n {
                let r1 = ridx;
                let r2 = ridx + dim;

                match r2 >= n {
                    true => continue,
                    false => (),
                }

                // for each possible cidx of same gap => sq
                for &c1 in &positions[r1] {
                    for &c2 in &positions[r2] {
                        if c2 == c1 + dim {
                            res += 1;
                        }
                    }
                }
            }
        }

        println!("Part 1 result: {}", res);
    }
}

