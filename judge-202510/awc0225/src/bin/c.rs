use proconio::{fastout, input, marker::Usize1};

#[fastout]
fn main() {
    input! {
        (n, q): (usize, usize),
        aaa: [[u32; n]; n],
    }

    let get_number = |stage: usize, row: usize, col: usize| {
        let (row, col) = match stage {
            0 => (row, col),
            1 => (col, n - 1 - row),
            2 => (n - 1 - row, n - 1 - col),
            3 => (n - 1 - col, row),
            _ => panic!(),
        };
        aaa[row][col]
    };

    let queries = (0..q).map(|_| Query::read());
    let mut stage = 0;
    for query in queries {
        match query {
            Query::Rotate => stage = (stage + 3) % 4,
            Query::Read { r, c } => println!("{}", get_number(stage, r, c)),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Query {
    Rotate,
    Read { r: usize, c: usize },
}

impl Query {
    fn read() -> Self {
        input! {
            qt: u8,
        }

        if qt == 1 {
            Query::Rotate
        } else {
            input! {
                (r, c): (Usize1, Usize1),
            }

            Query::Read { r, c }
        }
    }
}
