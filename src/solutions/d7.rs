use std::collections::HashMap;

use nalgebra::DMatrix;

use super::Solution;

pub struct Day;

#[derive(Debug)]
enum Rule {
    At {
        name: String,
        pos: (i64, i64),
    },
    Rel {
        name: String,
        offset: (i64, i64),
        other: String,
    },
    Betw {
        name: String,
        first: String,
        second: String,
    },
}

fn parse_coords(s: &str) -> (i64, i64) {
    let (x, y) = s
        .split_once(',')
        .unwrap_or_else(|| panic!("bad pair: {}", s));

    (
        x.parse().unwrap_or_else(|_| panic!("bad x: {}", x)),
        y.parse().unwrap_or_else(|_| panic!("bad y: {}", y)),
    )
}

fn parse_rule(line: &str) -> Rule {
    let tokens: Vec<&str> = line.split_whitespace().collect();

    match tokens.as_slice() {
        [name, "is", "at", xy] => Rule::At {
            name: name.to_string(),
            pos: parse_coords(xy),
        },
        [name, "is", offset, "from", other] => Rule::Rel {
            name: name.to_string(),
            offset: parse_coords(offset),
            other: other.to_string(),
        },
        [name, "is", "between", first, "and", second] => Rule::Betw {
            name: name.to_string(),
            first: first.to_string(),
            second: second.to_string(),
        },
        _ => panic!("unrecognized line: {:?}", line),
    }
}

impl Solution for Day {
    fn solve(&self, input: &[String]) {
        println!("Loaded {} lines", input.len());

        let rules: Vec<Rule> = input
            .iter()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty())
            .map(parse_rule)
            .collect();

        // println!("Rules {:?}", rules);

        part1(&rules);
        part2(&rules);
    }
}

fn midpoint(a: (i64, i64), b: (i64, i64)) -> (i64, i64) {
    let (mid_x, mid_y) = (a.0 + b.0, a.1 + b.1);
    (mid_x / 2, mid_y / 2)
}

fn part1(rules: &[Rule]) {
    let mut points: HashMap<String, (i64, i64)> = HashMap::new();

    loop {
        let mut updated = false;

        for rule in rules {
            match rule {
                Rule::At { name, pos } => {
                    if points.get(name) != Some(pos) {
                        points.insert(name.clone(), *pos);
                        updated = true;
                    }
                }
                Rule::Rel {
                    name,
                    offset,
                    other,
                } => {
                    if let Some(p) = points.get(other) {
                        let new_pos = (p.0 + offset.0, p.1 + offset.1);
                        if points.get(name) != Some(&new_pos) {
                            points.insert(name.clone(), new_pos);
                            updated = true;
                        }
                    }
                }
                Rule::Betw {
                    name,
                    first,
                    second,
                } => {
                    if points.contains_key(first) && points.contains_key(second) {
                        let a = points[first];
                        let b = points[second];
                        let mid = midpoint(a, b);

                        if points.get(name) != Some(&mid) {
                            points.insert(name.clone(), mid);
                            updated = true;
                        }
                    }
                }
            }
        }

        if !updated {
            break;
        }
    }

    let c1 = points.get("SHOVEL").unwrap();
    println!("Part1 result: {:?}", c1);

    /*
     * X is between WPFVPJ and WQRH
     * BBPB is between WPFVPJ and WQRH
     * NMFVVF is -31,+179 from BBPB
     * NMFVVF is -31,+179 from HQTN
     * JR is +59,+40 from HQTN
     */
    // let c2 = points.get("X").unwrap_or(&(-1, -1));
    // let c3 = points.get("BBPB").unwrap_or(&(-1, -1));
    // let c4 = points.get("HQTN").unwrap_or(&(-1, -1));
    // let c5 = points.get("JR").unwrap_or(&(-1, -1));
    // println!("Part2 result: {:?}", c2);
    // println!("Part2 result: {:?}", c3);
    // println!("Part2 result: {:?}", c4);
    // println!("Part2 result: {:?}", c5);
}

fn part2(rules: &[Rule]) {
    let mut idx: HashMap<&str, usize> = HashMap::new();
    fn id<'a>(idx: &mut HashMap<&'a str, usize>, s: &'a str) -> usize {
        let next = idx.len();
        *idx.entry(s).or_insert(next)
    }

    for rule in rules {
        match rule {
            Rule::At { name, .. } => {
                id(&mut idx, name);
            }
            Rule::Rel { name, other, .. } => {
                id(&mut idx, name);
                id(&mut idx, other);
            }
            Rule::Betw {
                name,
                first,
                second,
            } => {
                id(&mut idx, name);
                id(&mut idx, first);
                id(&mut idx, second);
            }
        }
    }

    let mut a = DMatrix::<f64>::zeros(rules.len(), idx.len());
    let mut b = DMatrix::<f64>::zeros(rules.len(), 2);

    /*
     * at: name = pos
     * rel: name - other = offset
     * betw: 2 * name - first - second = 0
     */
    for (r, rule) in rules.iter().enumerate() {
        match rule {
            Rule::At { name, pos } => {
                a[(r, idx[name.as_str()])] = 1.0;
                b[(r, 0)] = pos.0 as f64;
                b[(r, 1)] = pos.1 as f64;
            }
            Rule::Rel {
                name,
                offset,
                other,
            } => {
                a[(r, idx[name.as_str()])] = 1.0;
                a[(r, idx[other.as_str()])] = -1.0;
                b[(r, 0)] = offset.0 as f64;
                b[(r, 1)] = offset.1 as f64;
            }
            Rule::Betw {
                name,
                first,
                second,
            } => {
                a[(r, idx[name.as_str()])] = 2.0;
                a[(r, idx[first.as_str()])] = -1.0;
                a[(r, idx[second.as_str()])] = -1.0;
            }
        }
    }

    let sol = a
        .svd(true, true)
        .solve(&b, 1e-9)
        .expect("system could not be solved");

    let get_pt = |name: &str| {
        let i = idx[name];
        (sol[(i, 0)].round() as i64, sol[(i, 1)].round() as i64)
    };

    println!("Part2 result: {:?}", get_pt("X"));
}
