use proconio::input;

fn main() {
    input! {
        (n, m): (u32, u32),
    }

    println!("{}", n.saturating_sub(m));
}
