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
        dbg!(n, m);
        part1(input, &positions, n, m);
        part2(input, &positions, n, m);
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

fn part2(input: &[String], positions: &[Vec<usize>], n: usize, m: usize) -> i32 {
    // for rotated, the dist should remain the same
    // but instead we can compare coords, s.t.,
    // c1: {a1,b1} , c2: {a2, b2}
    // then abs(a1-a2) + abs(b1-b2) == dim
    let mut res = 0;

    let mut coords = Vec::new();
    for (r, cols) in positions.iter().enumerate() {
        for &c in cols {
            coords.push((r as isize, c as isize));
        }
    }

    // println!("Coords : {:?}", coords);

    for (i, &(r1, c1)) in coords.iter().enumerate() {
        for &(r2, c2) in &coords[i + 1..] {
            let dr = r2 - r1;
            let dc = c2 - c1;

            // only clockwise like dr > 0
            if dc <= 0 {
                continue;
            }

            let r3 = r2 + dc;
            let c3 = c2 - dr;
            let r4 = r1 + dc;
            let c4 = c1 - dr;

            let valid = |x: isize, y: isize| x >= 0 && x < n as isize && y >= 0 && y < m as isize;

            if valid(r3, c3)
                && input[r3 as usize].as_bytes()[c3 as usize] == b'#'
                && valid(r4, c4)
                && input[r4 as usize].as_bytes()[c4 as usize] == b'#'
            {
                res += 1;
            }
        }
    }

    println!("Part 2 result {}", res);
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part2_sample() {
        let input: Vec<String> = [
            "#..#..#", ".......", ".......", "#..#..#", ".......", ".......", "#..#..#",
        ]
        .into_iter()
        .map(String::from)
        .collect();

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

        assert_eq!(part2(&input, &positions, n, m), 6);
    }
}
