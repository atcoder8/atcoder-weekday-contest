use proconio::{input, marker::Chars};

fn main() {
    match solve() {
        Some(ans) => println!("{ans}"),
        None => println!("-1"),
    }
}

fn solve() -> Option<usize> {
    input! {
        (n, d): (usize, usize),
        ss: [Chars; n],
    }

    if ss.iter().flatten().all(|&ch| ch == '1') {
        return Some(n.min(d));
    }

    let mut cost = 0;
    let mut tt = vec![vec!['0'; d]; n];
    for i in 0..n {
        if (0..d).all(|j| ss[i][j] == '1') {
            (0..d).for_each(|j| tt[i][j] = '1');
            cost += 1;
        }
    }
    for j in 0..d {
        if (0..n).all(|i| ss[i][j] == '1') {
            (0..n).for_each(|i| tt[i][j] = '1');
            cost += 1;
        }
    }

    if ss == tt { Some(cost) } else { None }
}
