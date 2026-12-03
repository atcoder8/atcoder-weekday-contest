use proconio::{input, marker::Usize1};

fn main() {
    input! {
        (n, m): (usize, usize),
        aa: [Usize1; m],
    }

    let mut used = vec![false; n];
    for &a in &aa {
        used[a / 2] = true;
    }

    let ans = used.iter().filter(|&&v| v).count();
    println!("{ans}");
}
