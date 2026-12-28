use itertools::Itertools;
use proconio::input;

fn main() {
    input! {
        l: String,
        s: String,
    }

    let ans = s.chars().map(|ch| l.contains(ch)).dedup().count() - 1;
    println!("{ans}");
}
