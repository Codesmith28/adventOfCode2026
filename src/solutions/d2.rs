use std::vec;

use super::Solution;

pub struct Day;

/* adj matrix
 * roygbv; sz = 6
 * roygbv
 * roygbv
 * roygbv
 * r->r = sz
 * r->o = 1
 * r->y = 2
 * r->g = 3
 * r->b = 4
 * r->v = 5
 */

fn color_idx(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("invalid color: {c}"),
    }
}

impl Solution for Day {
    fn solve(&self, input: &[String]) {
        println!("Loaded {} lines", input.len());

        let key = "roygbv";
        let sz = key.len();

        let mut adj_mat = vec![vec![0; sz]; sz];
        (0..sz).for_each(|i| {
            (0..sz).for_each(|j| {
                if i == j {
                    adj_mat[i][j] = sz;
                } else if j > i {
                    adj_mat[i][j] = j - i;
                } else {
                    adj_mat[i][j] = sz - (i - j);
                }
            });
        });

        println!("{:?}", adj_mat);
        part1(&input[0], &adj_mat);
        part2(&input[0], &adj_mat);
    }
}

fn part1(input: &str, adj_mat: &[Vec<usize>]) {
    let mut res = 0;
    let mut prev_ch = 'r';
    for curr_ch in input.chars() {
        // print!("{}", ch);
        res += adj_mat[color_idx(prev_ch)][color_idx(curr_ch)];
        prev_ch = curr_ch;
    }

    println!("Result is: {}", res);
}

fn part2(input: &str, adj_mat: &[Vec<usize>]) {
    let key = "roygbv";
    let sub_key = &key[1..];
    let rev_tail: String = sub_key.chars().rev().collect();
    let rev_key = format!("{}{}", &key[..1], rev_tail);

    println!("reverse_key: {}", rev_key);

    let mut chars: Vec<char> = input.chars().collect();
    chars.sort_by_key(|&c| rev_key.find(c).unwrap());

    let maximized_chars: String = chars.into_iter().collect();
    part1(&maximized_chars, adj_mat);
}
