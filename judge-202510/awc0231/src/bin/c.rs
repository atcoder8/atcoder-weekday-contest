use proconio::input;

fn main() {
    println!("{}", solve());
}

fn solve() -> u64 {
    input! {
        (n, s, k, t): (usize, u64, usize, u64),
        xx: [u64; n],
    }

    let x1 = xx[0];
    let xn = xx[n - 1];

    let break_time = ((n - 1) / k) as u64 * t;

    if s < x1 {
        return xn - s + break_time;
    }

    if s > xn {
        return s - x1 + break_time;
    }

    // X_1 < S < X_N
    (s - x1).min(xn - s) + xn - x1 + break_time
}
