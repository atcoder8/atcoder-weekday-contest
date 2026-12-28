use std::collections::VecDeque;

use proconio::input;

fn main() {
    input! {
        (_n, k): (usize, usize),
        s: String,
    }

    let mut ans = 0;
    let mut dp1 = VecDeque::from([0_usize]);
    let mut dp2 = VecDeque::from(vec![0_usize; k + 1]);
    for ch in s.chars() {
        if dp1.is_empty() {
            dp1.push_front(1);
        } else {
            dp1[0] += 1;
        }
        if ch == '(' {
            dp1.push_front(0);
            dp2.push_front(0);
            dp2.truncate(k + 1);
            if dp1.len() > k {
                dp2.resize(k + 1, 0);
                dp2[k] += dp1[k];
                dp1.truncate(k);
            }
        } else {
            dp1.pop_front();
            dp2.pop_front();
            if !dp2.is_empty() {
                ans += dp2[0];
            }
        }
    }

    println!("{ans}");
}
