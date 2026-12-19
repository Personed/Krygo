use std::io::{self, BufRead};

fn main() {
    let mut input = io::stdin().lock();
    let mut line = String::new();
    input.read_line(&mut line).unwrap();
    let count: i64 = line.trim_end().parse().unwrap();
    let mut total = 0i64;
    for _ in 0..count {
        line.clear();
        input.read_line(&mut line).unwrap();
        let (track, time) = line.trim_end().split_once(',').unwrap();
        let ms: i64 = time.parse().unwrap();
        if track == "São Paulo" && ms < 90000 {
            total += ms;
        }
    }
    println!("{total}");
}
