use num::{BigInt, FromPrimitive, Zero};
use proconio::input;

fn main() {
    input! {
        (n, l, r): (usize, i64, i64),
        abcd: [(i64, i64, i64, i64); n],
    }

    let square_l = l.pow(2);
    let square_r = r.pow(2);

    let is_covered = |a: i64, b: i64, c: i64, d: i64| {
        let in_range = |square_dist: i64| square_l <= square_dist && square_dist <= square_r;

        let sd0 = a.pow(2) + b.pow(2);
        let sd1 = c.pow(2) + d.pow(2);

        if !in_range(sd0) || !in_range(sd1) {
            return false;
        }

        let [a, b, c, d] = &[a, b, c, d].map(|x| BigInt::from_i64(x).unwrap());

        let e = a - c;
        let f = b - d;
        let scale = &(e.pow(2) + f.pow(2));

        let p = &-(c * e + d * f);

        if *p < BigInt::zero() || scale < p {
            return true;
        }

        let scaled_square_dist =
            (a * p + c * (scale - p)).pow(2) + (b * p + d * (scale - p)).pow(2);
        scale.pow(2) * square_l <= scaled_square_dist
            && scaled_square_dist <= scale.pow(2) * square_r
    };

    let num_covered_cables = abcd
        .iter()
        .filter(|&&(a, b, c, d)| is_covered(a, b, c, d))
        .count();
    println!("{num_covered_cables}");
}
