use itertools::Itertools;
use proconio::{input, marker::Usize1};

fn main() {
    input! {
        (n, q): (usize, usize),
        cc: [u32; n],
        mut aa: [u32; n],
        st: [(Usize1, Usize1); q],
    }

    for &(s, t) in &st {
        let amount = aa[s].min(cc[t] - aa[t]);
        aa[s] -= amount;
        aa[t] += amount;
    }

    let output = aa.iter().join(" ");
    println!("{output}");
}
