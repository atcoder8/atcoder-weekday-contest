use proconio::input;

fn main() {
    input! {
        (a, p, q, t): (u32, u32, u32, u32),
    }

    let fee = p + t.saturating_sub(a) * q;
    println!("{fee}");
}
