use std::collections::{HashMap, VecDeque};

use super::Solution;

pub struct Day;

impl Solution for Day {
    fn solve(&self, input: &[String]) {
        let mut adj: HashMap<usize, Vec<usize>> = HashMap::new();

        for line in input {
            let (a, bs) = line.split_once('-').expect("a-b1,b2,...");
            let a: usize = a.parse().unwrap();
            for b in bs.split(',') {
                let b: usize = b.parse().unwrap();
                adj.entry(a).or_default().push(b);
                adj.entry(b).or_default().push(a);
            }
        }

        // println!("{:?}", adj.entry(1));
        // println!("{:?}", adj.entry(2));
        // println!("{:?}", adj.entry(3));

        part1(&adj);
        part2(&adj);
    }
}

fn part1(adj: &HashMap<usize, Vec<usize>>) {
    let mut dist: HashMap<usize, usize> = HashMap::new();
    let mut queue = VecDeque::new();

    for (&node, it) in adj {
        // corner or side on edge
        if it.len() < 4 {
            dist.insert(node, 0);
            queue.push_back(node);
        }
    }

    while let Some(node) = queue.pop_front() {
        let nxt_dist = dist[&node] + 1;
        for &it in &adj[&node] {
            if !dist.contains_key(&it) {
                dist.entry(it).insert_entry(nxt_dist);
                queue.push_back(it);
            }
        }
    }

    // farthest from edge
    let mut res = usize::MAX;
    let mut depth = 0;
    for (&node, &d) in &dist {
        if d > depth {
            depth = d;
            res = node;
        }
    }

    println!("Part1 result is {}", res);
}

// The light with ID 2 goes at coordinates 29,59.
// The light with ID 1 goes at coordinates 47,30.
// The light with ID 3 goes at coordinates 56,35.

fn manhattan(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

fn part2(adj: &HashMap<usize, Vec<usize>>) {
    let target = 2026;
    let c1 = (47, 30);
    let c2 = (29, 59);
    let c3 = (56, 35);

    let bfs = |start_node: usize| -> HashMap<usize, i32> {
        let mut dist: HashMap<usize, i32> = HashMap::new();
        let mut queue = VecDeque::new();

        dist.insert(start_node, 0);
        queue.push_back(start_node);

        while let Some(node) = queue.pop_front() {
            let nxt_dist = dist[&node] + 1;
            for &it in &adj[&node] {
                if !dist.contains_key(&it) {
                    dist.insert(it, nxt_dist);
                    queue.push_back(it);
                }
            }
        }

        dist
    };

    let dist1 = bfs(1);
    let dist2 = bfs(2);
    let dist3 = bfs(3);

    let candidates = |node: usize| -> Vec<(i32, i32)> {
        let d1 = dist1[&node];
        let d2 = dist2[&node];
        let d3 = dist3[&node];

        let x_low = c1.0 - d1;
        let x_high = c1.0 + d1;
        let y_low = c1.1 - d1;
        let y_high = c1.1 + d1;

        let mut res: Vec<(i32, i32)> = Vec::new();

        for x in x_low..=x_high {
            for y in y_low..=y_high {
                let curr = (x, y);
                if manhattan(curr, c1) == d1
                    && manhattan(curr, c2) == d2
                    && manhattan(curr, c3) == d3
                {
                    res.push(curr);
                }
            }
        }

        res
    };

    let mut res = candidates(target);

    for &node in adj.keys() {
        let cands = candidates(node);
        if cands.len() == 1 {
            let d4 = bfs(node)[&target];

            res = res
                .into_iter()
                .filter(|&p| manhattan(p, cands[0]) == d4)
                .collect();

            if res.len() == 1 {
                break;
            }
        }
    }

    println!("Part2 result {:?}", res);
}
