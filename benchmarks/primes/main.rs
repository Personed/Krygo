fn count_primes(limit: i64) -> i64 {
    if limit < 2 {
        return 0;
    }
    let mut count = 1;
    for n in (3..=limit).step_by(2) {
        let mut d = 3;
        while d * d <= n && n % d != 0 {
            d += 2;
        }
        if d * d > n {
            count += 1;
        }
    }
    count
}

fn main() {
    println!("{}", count_primes(1000000));
}
