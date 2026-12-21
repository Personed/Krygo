use super::*;
use std::io::{BufRead, BufReader, Read};
use std::net::TcpListener;
use std::thread;
use std::time::{Duration, Instant};

impl Project {
    fn build_app(&self) {
        self.ok(&["build", "-o", &format!("app{EXE_SUFFIX}")]);
    }
    fn app(&self, args: &[&str]) -> Output {
        Command::new(self.0.join(format!("app{EXE_SUFFIX}")))
            .args(args)
            .current_dir(&self.0)
            .output()
            .unwrap()
    }
}
#[test]
fn manifest_preserves_sources_and_supports_project_local_packages() {
    let source = "import scoring as s fn main() uses Console {print(s::double(21))}";
    let p = Project::new(source);
    p.write(".gitignore", "# keep\n");
    p.ok(&["init"]);
    assert!(!p.run(&["init"], "").status.success());
    assert_eq!(fs::read_to_string(p.0.join("main.kg")).unwrap(), source);
    assert_eq!(
        fs::read_to_string(p.0.join(".gitignore")).unwrap(),
        "# keep\n"
    );
    failed(p.run(&["new", "--lib"], ""), "invalid arguments");
    p.ok(&["new", "--lib", "points"]);
    failed(p.run(&["add", "import", "points"], ""), "package name");
    p.ok(&["add", "scoring", "points"]);
    assert!(p.ok(&["info"]).contains("scoring = points"));
    failed(p.run(&["add", "scoring", "points"], ""), "already exists");
    assert_eq!(p.ok(&["run", "."]), "42\n");
    assert!(p.ok(&["test"]).ends_with("1 passed\n"));
    p.ok(&["remove", "scoring"]);
    assert!(p.0.join("points/lib.kg").exists());
    failed(p.run(&["check"], ""), "E080");
    failed(p.run(&["add", "scoring", "../points"], ""), "relative");
}

#[test]
fn project_entry_and_manifest_errors_are_reported_early() {
    let p = Project::new("bad");
    fs::create_dir(p.0.join("src")).unwrap();
    p.write(
        "src/start.kg",
        "import numbers fn main() uses Console {print(answer())}",
    );
    p.write("src/numbers.kg", "pub fn answer()->Int{return 42}");
    let valid =
        "[package]\nname = \"demo\"\nversion = \"0.3.0\"\nentry = \"src/start.kg\" # value\n";
    p.write("krygo.toml", valid);
    assert_eq!(p.ok(&["run"]), "42\n");
    assert!(p.ok(&["info", "."]).contains("demo 0.3.0"));
    for malformed in [
        valid.replace("0.3.0", "3"),
        valid.replace("src/start.kg", "../start.kg"),
        valid.replace("entry", "enrty"),
        format!("{valid}name = \"abc\"\n"),
        format!("{valid}[dependencies]\nstd = \"x\"\n"),
    ] {
        p.write("krygo.toml", &malformed);
        failed(p.run(&["check"], ""), "krygo.toml:");
    }
}
#[test]
fn namespaced_types_functions_enums_and_generics_keep_their_identity() {
    let p = Project::new(
        r#"
        import a as x
        import b as y
        fn identity<T>(value:T)->T{return value}
        fn main(){
            let n:x::Score=x::score()
            let m:y::Score=y::Score(total: 5)
            assert_eq(n.total, 7)
            assert_eq(y::score().total, 2)
            assert_eq(identity<y::Score>(m).total, 5)
            let state:y::State=y::State::Ranked(25)
            let other=x::State::Empty
            assert_eq(match state {y::State::Ranked(v)=>v,y::State::Empty=>0}, 25)
            assert_eq(match other {x::State::Ranked(v)=>v,x::State::Empty=>0}, 0)
        }"#,
    );
    for (file, n) in [("a.kg", 7), ("b.kg", 2)] {
        p.write(
            file,
            &format!(
                r#"
            pub struct Score{{total:Int}}
            pub enum State{{Empty,Ranked(Int)}}
            fn points()->Int{{return {n}}}
            pub fn score()->Score{{return Score(total:points())}}
        "#
            ),
        )
    }
    p.ok(&["run"]);
    p.write(
        "main.kg",
        "import a as x import b as y fn f()->x::Score{return y::score()}",
    );
    failed(p.run(&["check"], ""), "E030");
}

#[test]
fn json_is_strict_bounded_and_round_trips_native_values() {
    let p = Project::new(include_str!("../../examples/data.kg"));
    assert!(p.ok(&["test"]).ends_with("4 passed\n"));
    assert_eq!(
        p.ok(&["run"]),
        "{\"driver\":\"JOSÉ\",\"points\":[25,18,25]}\n"
    );
    p.write(
        "main.kg",
        r#"import std::json test "size limits" {
        var data="a"
        for i in 0..20 {data=data+data}
        assert(!json::parse(data+"x").is_ok())
        assert(!json::stringify(Json::String(data)).is_ok())
        var exact=""
        var chunk="\n"
        for i in 0..19 {
            exact=exact+chunk
            chunk=chunk+chunk
        }
        assert(json::stringify(Json::String(exact)).is_ok())
        assert(!json::stringify(Json::String(exact+"x")).is_ok())
    }
    test "plain UTF-8 runs keep escape boundaries and byte offsets" {
        let parsed=json::parse("\"🏁ação\\n東京\\u00e9!\"")
        assert_eq(parsed.unwrap_or(Json::Null),Json::String("🏁ação\n東京é!"))
        assert_eq(json::stringify(Json::String("🏁ação\n東京é!")),Ok("\"🏁ação\\n東京é!\""))
        let escapes=json::parse("\"é\\u0000\\t\\\"東京\\\\\\r\"").unwrap_or(Json::Null)
        assert_eq(json::stringify(escapes),Ok("\"é\\u0000\\t\\\"東京\\\\\\r\""))
        assert_eq(json::parse("\"é\n\""),Err("JSON at byte 4: unescaped control character"))
        assert_eq(json::parse("\"🏁"),Err("JSON at byte 5: unterminated string"))
    }"#,
    );
    p.ok(&["test"]);
}

#[test]
fn file_grants_are_independent_and_failed_effects_are_replayable() {
    let p = Project::new(
        r#"import std::fs
        fn main() uses Console,FileRead,FileWrite {
            print(fs::read("hello").unwrap_or("blocked"))
            print(fs::write("answer","ok").is_ok())
        }"#,
    );
    p.write("hello", "olá");
    p.build_app();
    assert_eq!(success(p.app(&["--record", "no.ktr"])), "blocked\nfalse\n");
    assert!(!p.0.join("answer").exists());
    assert_eq!(success(p.app(&["--allow-read", "."])), "olá\nfalse\n");
    assert!(!p.0.join("answer").exists());
    assert_eq!(success(p.app(&["--allow-write", "."])), "blocked\ntrue\n");
    assert_eq!(fs::read_to_string(p.0.join("answer")).unwrap(), "ok");
    assert_eq!(success(p.app(&["--replay", "no.ktr"])), "blocked\nfalse\n");
    failed(
        p.app(&["--allow-read", ".", "--allow-read", "."]),
        "duplicate option",
    );
    failed(
        p.app(&["--allow-write", ".", "--replay", "no.ktr"]),
        "no grants",
    );
}

#[test]
fn file_boundaries_and_replay_never_reissue_effects() {
    let source = r#"import std::fs as files
        fn main() uses Console,FileRead,FileWrite {
            for path in ["../outside","/absolute","a/../b","a\\b","C:/bad","","sub/","sub","./x","live.ktr"] {
                assert(!files::write(path,"bad").is_ok())
                assert(!files::read(path).is_ok())
            }
            assert(!files::read("invalid").is_ok())
            assert(!files::read("big").is_ok())
            assert_eq(len(files::read("limit").unwrap_or("")),1048576)
            assert(!files::write("limit",files::read("limit").unwrap_or("")+"!").is_ok())
            assert_eq(files::exists("sub/a"),Ok(false))
            assert_eq(files::create("sub/a","olá"),Ok(4))
            assert(!files::create("sub/a","repeat").is_ok())
            assert_eq(files::read("sub/a"),Ok("olá"))
            assert_eq(files::write("sub/a","new"),Ok(3))
            assert_eq(files::exists("sub/a"),Ok(true))
            print(files::read("sub/a").unwrap_or(""))
        }"#;
    let p = Project::new(source);
    fs::create_dir_all(p.0.join("data/sub")).unwrap();
    p.write("outside", "preserve");
    fs::write(p.0.join("data/invalid"), [255]).unwrap();
    p.write("data/big", &"x".repeat(1048577));
    p.write("data/limit", &"x".repeat(1048576));
    let live = p.ok(&[
        "run",
        "--record",
        "data/live.ktr",
        "--allow-read",
        "data",
        "--allow-write",
        "data",
    ]);
    assert_eq!(live, "new\n");
    assert_eq!(fs::read_to_string(p.0.join("data/sub/a")).unwrap(), "new");
    assert_eq!(fs::read_to_string(p.0.join("outside")).unwrap(), "preserve");
    fs::rename(p.0.join("data/live.ktr"), p.0.join("live.ktr")).unwrap();
    fs::remove_dir_all(p.0.join("data")).unwrap();
    assert_eq!(p.ok(&["replay", "main.kg", "live.ktr"]), live);
    assert!(!p.0.join("data").exists());
    p.write("main.kg", &source.replace("\"new\"", "\"NEW\""));
    failed(
        p.run(&["replay", "main.kg", "live.ktr"], ""),
        "fs.write arguments changed",
    );
}
#[cfg(unix)]
#[test]
fn files_refuse_symlinks_and_special_files() {
    use std::os::unix::fs::symlink;
    let p = Project::new(
        r#"import std::fs fn main() uses FileRead,FileWrite {
        for name in ["dir/outside","file","broken","device"] {
            assert(!fs::read(name).is_ok())
            assert(!fs::exists(name).is_ok())
            assert(!fs::write(name,"no").is_ok())
        }
    }"#,
    );
    fs::create_dir(p.0.join("data")).unwrap();
    p.write("outside", "keep");
    for (file, dest) in [
        ("dir", ".."),
        ("file", "../outside"),
        ("broken", "../nothing"),
        ("device", "/dev/null"),
    ] {
        symlink(dest, p.0.join("data").join(file)).unwrap();
    }
    p.ok(&["run", "--allow-read", "data", "--allow-write", "data"]);
    assert_eq!(fs::read_to_string(p.0.join("outside")).unwrap(), "keep");
}

#[test]
fn http_origin_status_post_bounds_and_offline_replay() {
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let origin = format!("http://{}", server.local_addr().unwrap());
    let source = r#"import std::http
        fn main() uses Console,Network {
            let url = "ORIGIN"
            let a = http::get(url+"/result?day=1").unwrap_or(HttpResponse(status:0,body:""))
            print("{a.status} {a.body}")
            let b = http::post(url+"/scores","{{\"pilot\":\"João\"}}").unwrap_or(a)
            print("{b.status} {b.body}")
            let c = http::get(url+"/next").unwrap_or(a)
            print(c.status)
            assert(!http::get(url+"/huge").is_ok())
            assert(!http::get(url+"@example.invalid/").is_ok())
            assert(!http::get(url+".example.invalid").is_ok())
            assert(!http::get(url+"/bad\n").is_ok())
        }"#
    .replace("ORIGIN", &origin);
    let p = Project::new(&source);
    server.set_nonblocking(true).unwrap();
    let worker = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(45);
        let mut requests = vec![];
        while requests.len() < 4 {
            let (mut stream, _) = match server.accept() {
                Ok(client) => client,
                Err(e)
                    if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline =>
                {
                    thread::sleep(Duration::from_millis(10));
                    continue;
                }
                Err(e) => panic!("HTTP test server: {e}"),
            };
            stream.set_nonblocking(false).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut reader = BufReader::new(&stream);
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            let mut length = 0;
            let mut json = false;
            loop {
                let mut header = String::new();
                reader.read_line(&mut header).unwrap();
                if header.trim().is_empty() {
                    break;
                }
                let lower = header.to_lowercase();
                if let Some(s) = lower.strip_prefix("content-length:") {
                    length = s.trim().parse().unwrap()
                }
                if lower.trim() == "content-type: application/json" {
                    json = true
                }
            }
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            let (status, content) = match requests.len() {
                0 => ("404 Not Found", "no race"),
                1 => ("201 Created", "saved"),
                2 => ("302 Found\r\nLocation: /do-not-follow", ""),
                _ => ("200 OK", ""),
            };
            requests.push((
                line.trim().to_owned(),
                json,
                String::from_utf8(body).unwrap(),
            ));
            let size = if requests.len() == 4 {
                1_048_577
            } else {
                content.len()
            };
            write!(
                stream,
                "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: {size}\r\n\r\n{content}"
            )
            .unwrap();
        }
        requests
    });
    let live = p.ok(&["run", "--allow-net", &origin, "--record", "net.ktr"]);
    assert_eq!(live, "404 no race\n201 saved\n302\n");
    let calls = worker.join().unwrap();
    assert!(calls[0].0.starts_with("GET /result?day=1 "));
    assert!(calls[1].0.starts_with("POST /scores "));
    assert!(calls[1].1);
    assert_eq!(calls[1].2, r#"{"pilot":"João"}"#);
    assert!(calls[2].0.starts_with("GET /next "));
    assert!(calls[3].0.starts_with("GET /huge "));
    assert_eq!(p.ok(&["replay", "main.kg", "net.ktr"]), live);
    p.write("main.kg", &source.replace("João", "Ana"));
    failed(
        p.run(&["replay", "main.kg", "net.ktr"], ""),
        "http.post arguments changed",
    );
}

#[test]
fn http_fails_closed_without_exact_grant() {
    let p = Project::new(include_str!("../../examples/http.kg"));
    for args in [
        vec!["run"],
        vec![
            "run",
            "--allow-net",
            "https://localhost:1001",
            "--allow-net",
            "http://localhost:1002",
        ],
    ] {
        assert!(success(p.run(&args, "http://localhost:1001/title\n")).contains("Network denied"));
    }
    for bad in [
        "https://host/",
        "file://host",
        "https://u@host",
        "https://host:0",
        "https://host:65536",
        "http://host?query",
    ] {
        failed(
            p.run(&["run", "--allow-net", bad], ""),
            "expected --allow-net",
        );
    }
}

fn profile_project() -> Project {
    let p = vertice();
    p.write("saves.kg", include_str!("../../examples/vertice/saves.kg"));
    p.write(
        "profile.kg",
        include_str!("../../examples/vertice/profile.kg"),
    );
    p.write(
        "recover.kg",
        include_str!("../../examples/vertice/recover.kg"),
    );
    p.write(
        "krygo.toml",
        include_str!("../../examples/vertice/krygo.toml"),
    );
    fs::create_dir(p.0.join("data")).unwrap();
    p
}

#[test]
fn vertice_migrates_then_resumes_without_repaying_or_writing_during_replay() {
    let p = profile_project();
    let season = include_str!("../../examples/vertice/season.txt")
        .lines()
        .collect::<Vec<_>>();
    let legacy = format!(
        "BEGIN VERTICE 1\n{}\n{}\nEND VERTICE 1\n",
        season[0], season[1]
    );
    p.write("data/profile.v1", &legacy);
    let args = ["run", ".", "--allow-read", "data", "--allow-write", "data"];
    let first = success(p.run(&args, "save\nend\n"));
    assert!(first.contains("Saldo final | 5000 créditos"));
    let file = p.0.join("data/profile.json");
    let old = fs::read_to_string(&file).unwrap();
    assert_eq!(
        fs::read_to_string(p.0.join("data/profile.v1")).unwrap(),
        legacy
    );
    let input = format!("{}\n{}\n{}\nsave\nend\n", season[1], season[2], season[3]);
    let mut record = args.to_vec();
    record.extend(["--record", "final.ktr"]);
    let resumed = success(p.run(&record, &input));
    assert!(resumed.contains("Saldo final | 13350 créditos"));
    assert!(resumed.contains("1º | me | Você | 68 pts"));
    assert_eq!(resumed.matches("Prêmio |").count(), 2);
    assert_eq!(
        fs::read_to_string(p.0.join("data/profile.backup.json")).unwrap(),
        old
    );
    assert!(fs::read_to_string(&file).unwrap().contains("\"version\":2"));
    fs::remove_dir_all(p.0.join("data")).unwrap();
    assert_eq!(p.ok(&["replay", ".", "final.ktr"]), resumed);
    assert!(!p.0.join("data").exists());
}

#[test]
fn vertice_preserves_bad_primary_and_validates_backup_before_restoration() {
    let p = profile_project();
    let file = p.0.join("data/profile.json");
    let broken = r#"{"format":"vertice","version":99}"#;
    let backup = r#"{"format":"vertice","version":2,"journal":["start 0 0 7"],"credits":0}"#;
    p.write("data/profile.json", broken);
    p.write("data/profile.backup.json", "invalid");
    let args = [
        "run",
        "recover.kg",
        "--allow-read",
        "data",
        "--allow-write",
        "data",
    ];
    assert!(p
        .ok(&["run", "--allow-read", "data"])
        .contains("Versão de perfil incompatível"));
    assert!(p.ok(&args).contains("Falha ao recuperar"));
    assert_eq!(fs::read_to_string(&file).unwrap(), broken);
    p.write("data/profile.backup.json", backup);
    assert!(p.ok(&args).contains("Perfil recuperado"));
    assert_eq!(fs::read_to_string(&file).unwrap(), backup);
    assert_eq!(
        fs::read_to_string(p.0.join("data/profile.before-restore.json")).unwrap(),
        broken
    );
    assert!(p.ok(&args).contains("Falha ao recuperar"));
    assert!(p.ok(&["test"]).ends_with("10 passed\n"));
}
