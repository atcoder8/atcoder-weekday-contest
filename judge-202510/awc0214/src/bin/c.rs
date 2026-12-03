use std::collections::BTreeSet;

use itertools::Itertools;
use proconio::{fastout, input, marker::Usize1};

#[fastout]
fn main() {
    input! {
        (n, q): (usize, usize),
        xx: [u32; n],
    }

    let queries = (0..q).map(|_| Query::read());

    let mut dangerous_set = BTreeSet::<u32>::new();

    for query in queries {
        match query {
            Query::Add(s) => {
                dangerous_set.insert(s);
            }
            Query::Judge { a, b } => {
                let is_safe = !dangerous_set.contains(&(xx[a] + xx[b]));
                println!("{}", if is_safe { "YES" } else { "NO" });
            }
            Query::Count { l, r } => {
                let is_safe_team = |levels: &[u32]| {
                    levels
                        .iter()
                        .array_combinations()
                        .all(|[a, b]| !dangerous_set.contains(&(a + b)))
                };

                let num_safe_teams = xx[l..r]
                    .chunks_exact(3)
                    .filter(|chunk| is_safe_team(chunk))
                    .count();
                println!("{num_safe_teams}");
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Query {
    Add(u32),
    Judge { a: usize, b: usize },
    Count { l: usize, r: usize },
}

impl Query {
    fn read() -> Self {
        input! {
            qt: u8,
        }

        match qt {
            1 => {
                input! {
                    s: u32,
                }

                Query::Add(s)
            }
            2 => {
                input! {
                    (a, b): (Usize1, Usize1),
                }

                Query::Judge { a, b }
            }
            3 => {
                input! {
                    l: Usize1,
                    r: usize,
                }

                Query::Count { l, r }
            }
            _ => panic!(),
        }
    }
}
