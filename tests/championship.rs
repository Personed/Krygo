//! End-to-end oracle for the Vértice terminal protocol. Generate 180 seasons
//! using a reproducible shuffle. Check all eight rows after every race.
use std::fmt::Write as _;
use std::io::Write as _;
use std::process::{Command, Stdio};

const POINTS: [i32; 8] = [25, 18, 15, 12, 10, 8, 6, 4];
const PAY: [i32; 8] = [5000, 3350, 2350, 1700, 1250, 925, 650, 400];
const ROUTES: [&[usize]; 3] = [&[0, 6, 4], &[1, 7, 6, 2], &[3, 0, 5, 4, 1]];
const GRID: [&str; 8] = ["me", "bot0", "bot1", "bot2", "bot3", "bot4", "bot5", "bot6"];

struct Shuffle(u32);
impl Shuffle {
    fn index(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(48271).wrapping_add(1);
        (self.0 >> 8) as usize % n
    }
}

#[test]
fn standings_match_the_reference_after_each_round() {
    championship("rust");
}

#[test]
fn native_championship_matches_the_reference_without_rustc() {
    championship("native");
}

fn championship(backend: &str) {
    let mut input = String::new();
    let mut reference = vec![];
    let mut rng = Shuffle(142);
    let mut balance = 0;
    let mut best = [9; 3];
    for season in 0..180 {
        let cup = season % 3;
        let car = (season / 3) % 12;
        let seed = rng.index(100000);
        writeln!(input, "restart {cup} {car} {seed}").unwrap();
        let mut score = [0; 8];
        let mut wins = [0; 8];
        let mut last = [0; 8];
        for (round, track) in ROUTES[cup].iter().enumerate() {
            let mut grid = [0, 1, 2, 3, 4, 5, 6, 7];
            for i in (1..8).rev() {
                grid.swap(i, rng.index(i + 1));
            }
            let player = grid.iter().position(|&id| id == 0).unwrap();
            let classified = player + 1 + rng.index(8 - player);
            let mut tokens = vec![];
            for (i, &id) in grid.iter().enumerate() {
                last[id] = i;
                if i < classified {
                    score[id] += POINTS[i];
                    wins[id] += i32::from(i == 0);
                    tokens.push(GRID[id].to_string());
                } else {
                    tokens.push(format!("{}:dnf", GRID[id]));
                }
            }
            writeln!(
                input,
                "race {cup} event{season}-{round} {track} 91000 {}",
                tokens.join(",")
            )
            .unwrap();
            balance += PAY[player];
            grid.sort_by_key(|&id| (-score[id], -wins[id], last[id]));
            if round + 1 == ROUTES[cup].len() {
                let place = grid.iter().position(|&id| id == 0).unwrap() + 1;
                best[cup] = best[cup].min(place);
            }
            reference.push((grid, score, wins, last, PAY[player], balance, best[cup]));
        }
    }
    input.push_str("end\n");
    assert_eq!(reference.len(), 720);
    let mut command = Command::new(env!("CARGO_BIN_EXE_krygo"));
    if backend == "native" {
        command
            .env("RUSTC", "unavailable-rustc")
            .env("KRYGO_MEMORY_STATS", "1");
    }
    let mut child = command
        .args(["run", "--target", backend, "examples/vertice/main.kg"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Drain output concurrently so a full stdout pipe cannot block the writer.
    let mut stdin = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let out = child.wait_with_output().unwrap();
    writer.join().unwrap().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    if backend == "native" {
        let stats = String::from_utf8(out.stderr).unwrap();
        assert!(stats.contains("live=0 "), "{stats}");
        let collections: usize = stats
            .split("collections=")
            .nth(1)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        assert!(collections > 10, "{stats}");
        eprintln!("{stats}");
    }
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(!text.contains("Erro |"));
    let mut lines = text.lines();
    for (round, (grid, score, wins, last, paid, total, medal)) in reference.iter().enumerate() {
        let line = lines.find(|l| l.starts_with("Prêmio |")).unwrap();
        assert_eq!(line, format!("Prêmio | +{paid} créditos"));
        assert!(lines
            .next()
            .unwrap()
            .ends_with(&format!("créditos {total}")));
        if *medal <= 8 {
            assert_eq!(
                lines.next().unwrap(),
                format!("Melhor classificação {medal}º")
            );
        }
        for (rank, &id) in grid.iter().enumerate() {
            let row = lines.next().unwrap();
            let cols = row.split(" | ").collect::<Vec<_>>();
            assert_eq!(cols.len(), 6, "round {round}: {row}");
            assert_eq!(cols[0], format!("{}º", rank + 1));
            assert_eq!(cols[1], GRID[id], "round {round}: {row}");
            assert_eq!(cols[3], format!("{} pts", score[id]));
            assert_eq!(cols[4], format!("vitórias {}", wins[id]));
            assert_eq!(cols[5], format!("última {}", last[id] + 1));
        }
    }
    assert_eq!(
        lines.last().unwrap(),
        format!("Saldo final | {balance} créditos")
    );
}
