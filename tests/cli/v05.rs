use super::*;

#[test]
fn ordered_reads_replay_without_files_and_check_worker_arguments() {
    let src = include_str!("../../examples/batch.kg");
    let p = Project::new(src);
    assert!(p.ok(&["test"]).contains("1 passed"));
    assert!(p.ok(&["run"]).contains("FileRead denied"));
    p.write("blue.txt", "Vértice\n");
    p.write("red.txt", "42");
    let live = p.ok(&["run", "--record", "batch.ktr", "--allow-read", "."]);
    assert_eq!(live, "Vértice\n42\n");
    for file in ["blue.txt", "red.txt"] {
        fs::remove_file(p.0.join(file)).unwrap();
    }
    let replay = ["replay", "main.kg", "batch.ktr"];
    assert_eq!(p.ok(&replay), live);
    p.write("main.kg", &src.replace("blue.txt", "other.txt"));
    failed(p.run(&replay, ""), "arguments changed");
    p.write("main.kg", &src.replace("2, load", "1, load"));
    failed(p.run(&replay, ""), "batch arguments changed");
}

#[test]
fn nested_workers_and_short_circuit_replay() {
    let p = Project::new(
        r#"
        import std::task
        fn time(n:Int)->Int uses Clock {return now_ms()+n}
        fn nest(n:Int)->Int uses Clock {
            let times=task::batch([n],1,time)
            return times[0].unwrap_or(0)
        }
        fn check(n:Int)->Result<Int,Int> uses Clock {
            let stamp=now_ms()
            if n<0{return Err(n)}
            return Ok(stamp)
        }
        fn main() uses Console,Clock{
            for t in task::batch([1,2],2,nest){print(t)}
            match task::try_map([-4,-5,3,4,5],2,check){
                Ok(xs)=>{print(0)}
                Err(n)=>{print(n)}
            }
        }
    "#,
    );
    let live = p.ok(&["run", "--record", "a.ktr"]);
    assert!(live.ends_with("-4\n"));
    let log = fs::read_to_string(p.0.join("a.ktr")).unwrap();
    assert_eq!(
        log.lines()
            .filter(|line| line.starts_with("task.item\t"))
            .count(),
        4
    );
    assert_eq!(p.ok(&["replay", "main.kg", "a.ktr"]), live);
    p.write("bad.ktr", &log.replacen("task.item\t", "task.item\t00", 1));
    failed(
        p.run(&["replay", "main.kg", "bad.ktr"], ""),
        "worker replay mismatch",
    );
}

#[test]
fn tls_run_requires_a_complete_pair() {
    let p = Project::new(include_str!("../../examples/server.kg"));
    failed(
        p.run(&["run", "--tls-cert", "missing.pem"], ""),
        "provide both",
    );
    failed(
        p.run(&["run", "--tls-key", "missing.pem"], ""),
        "provide both",
    );
    failed(p.run(&["build", "--tls", "--tls"], ""), "invalid arguments");
}

#[test]
fn local_packages_resolve_recursively_and_navigation_uses_the_same_paths() {
    let p = Project::new("import cup fn main() uses Console{print(cup::score())}");
    p.ok(&["init"]);
    p.ok(&["new", "--lib", "cup"]);
    p.ok(&["new", "--lib", "cup/points"]);
    p.write(
        "cup/krygo.toml",
        "[package]\nname = \"cup\"\nversion = \"1.0.0\"\n[dependencies]\npoints = \"points\"\n",
    );
    p.write(
        "cup/lib.kg",
        "import points pub fn score()->Int{return points::double(34)}",
    );
    p.ok(&["add", "cup", "cup"]);
    assert_eq!(p.ok(&["run"]), "68\n");
    assert!(p.ok(&["info"]).contains("cup -> points"));
    assert!(!p.0.join("krygo.lock").exists());
    let output = success(p.run(
        &["definition", "main.kg", "1", "36", "--stdin"],
        "import points fn f(){let n=points::double(1)}",
    ));
    assert!(
        output.contains("lib.kg") && output.contains("points"),
        "{output}"
    );
    failed(
        p.run(&["definition", "main.kg", "0", "1"], ""),
        "invalid arguments",
    );
    p.ok(&["new", "--lib", "other"]);
    failed(
        p.run(&["add", "points", "other"], ""),
        "conflicting sources",
    );
    p.ok(&["remove", "cup"]);
    assert!(!p.ok(&["info"]).contains("points"));
}
