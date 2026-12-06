use super::Solution;

pub struct Day;

impl Solution for Day {
    fn solve(&self, input: &[String]) {
        println!("Loaded {} lines", input.len());
        // println!("{:?}", input);

        part1(input);
        part2(input);
    }
}

fn min_instructions(pattern: &str) -> usize {
    let chars: Vec<char> = pattern.chars().collect();
    let len = chars.len();
    if len == 0 {
        return 0;
    }

    // for each and every sub
    for sub_len in 1..=len {
        let mut poss = true;
        let mut vis: Vec<Option<char>> = vec![None; len];

        // try entire string
        for (i, &ch) in chars.iter().enumerate() {
            if ch == '?' {
                continue;
            }
            let idx = i % sub_len;
            match vis[idx] {
                Some(c) => {
                    if c != ch {
                        poss = false;
                        break;
                    }
                }
                None => vis[idx] = Some(ch),
            }
        }

        if poss {
            return sub_len;
        }
    }

    len
}

fn part1(input: &[String]) {
    let res = input
        .iter()
        .map(|pattern| min_instructions(pattern))
        .sum::<usize>();

    println!("Part1 result: {}", res);
}

fn part2(input: &[String]) {
    let pattern: String = input.iter().map(|s| s.as_str()).collect();
    // println!("Big pattern: {}", pattern);
    let res = min_instructions(&pattern);
    println!("Part1 result: {}", res);
}
