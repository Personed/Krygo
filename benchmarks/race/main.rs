fn simulate(rounds: i64) -> i64 {
    let mut pace = 7;
    let mut total = 0;
    for i in 0..rounds {
        pace = (pace * 37 + i) % 1000003;
        if pace < 250000 {
            total += 3;
        } else if pace < 500000 {
            total += 2;
        } else {
            total += 1;
        }
    }
    total
}

fn main() {
    println!("{}", simulate(2000000));
}
