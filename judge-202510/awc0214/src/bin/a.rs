use proconio::input;

fn main() {
    input! {
        (a, b, c): (u64, u64, u64),
    }

    println!("{}", b * c / a);
}
