use itertools::Itertools;
use proconio::input;

fn main() {
    input! {
        n: usize,
        abc: [(u64, u64, u64); n],
    }

    let mut dp = [0, abc[0].2];
    for (&(prev_a, prev_b, _), &(a, b, c)) in abc.iter().tuple_windows() {
        let calc_cost = |prev_swap: usize, swap: usize, c: u64| {
            let (prev_a, prev_b) = if prev_swap == 0 {
                (prev_a, prev_b)
            } else {
                (prev_b, prev_a)
            };
            let (a, b) = if swap == 0 { (a, b) } else { (b, a) };
            dp[prev_swap] + prev_a.abs_diff(a) + prev_b.abs_diff(b) + c * swap as u64
        };

        dp = [0, 1].map(|swap| {
            [0, 1]
                .into_iter()
                .map(|prev_swap| calc_cost(prev_swap, swap, c))
                .min()
                .unwrap()
        });
    }

    println!("{}", dp[0].min(dp[1]));
}
