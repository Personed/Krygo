use krygo::{compile, Target};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

struct Project(PathBuf);

impl Project {
    fn new(source: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "krygo-stdlib13-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        fs::write(root.join("main.kg"), source).unwrap();
        Self(root)
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_krygo"))
            .current_dir(&self.0)
            .args(args)
            .env("KRYGO_LABEL", "blue")
            .env("KRYGO_API_TOKEN", "fictional-token")
            .env("KRYGO_OTHER", "never-export")
            .env_remove("KRYGO_UNSET")
            .output()
            .unwrap()
    }

    fn ok(&self, args: &[&str]) -> String {
        let output = self.run(args);
        assert!(output.status.success(), "{args:?} {output:?}");
        String::from_utf8(output.stdout).unwrap()
    }

    fn fails(&self, args: &[&str], expected: &str) {
        let output = self.run(args);
        assert!(!output.status.success(), "{output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(expected),
            "{output:?}"
        );
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn declarations_enforce_effects_and_worker_types() {
    let imports = r#"
        import std::env
        import std::bytes
        import std::time
        import std::log
        import std::task
        import std::http
        fn lookup(i:Int)->String uses Env {return env::get("KRYGO_LABEL").unwrap_or("")}
        fn square(i:Int)->Int {return i*i}
    "#;
    for (body, code) in [
        (r#"let value=env::get("KRYGO_LABEL")"#, "E040"),
        ("let value=lookup(1)", "E040"),
        ("let value=time::now_ms()", "E040"),
        ("let value=time::sleep_ms(1)", "E040"),
        (r#"let value=bytes::read("a")"#, "E040"),
        (r#"let value=bytes::write("a",[0])"#, "E040"),
        (r#"log::info("message",{})"#, "E040"),
        ("let value=http::shutdown()", "E040"),
        ("let value=http::cancelled()", "E040"),
        ("let value=task::batch_until([1],1,square)", "E090"),
        ("let value=task::batch_timeout([1],1,10,square)", "E040"),
        ("let value=task::batch_timeout([1],1,square)", "E054"),
        ("let value=task::batch([1],1,lookup)", "E090"),
    ] {
        let source = format!("{imports} fn caller(){{{body}}}");
        let error = compile(&source, Target::Check).unwrap_err();
        assert_eq!(error.code, code, "{body}: {error:?}");
    }
}

#[test]
fn portable_paths_dates_and_encoding_examples() {
    let project = Project::new(include_str!("../examples/standard.kg"));
    assert!(project.ok(&["test"]).contains("3 passed"));
    let output = project.ok(&["run", "--allow-env", "KRYGO_LABEL"]);
    let json: serde_json::Value = serde_json::from_str(&output).unwrap();
    assert_eq!(json["level"], "info");
    assert_eq!(json["fields"]["base64"], "Ymx1ZQ==");
}

#[test]
fn guarded_route_fails_closed_and_logs_only_status() {
    let source = include_str!("../examples/guard.kg");
    let project = Project::new(source);
    assert!(project.ok(&["test"]).contains("2 passed"));
    // Exercise the real middleware without starting a listener or writing
    // request contents to a trace. Verify the complete application output.
    let source = source.replace("fn main()", "fn serve_once()");
    fs::write(project.0.join("main.kg"), format!(r#"
        {source}
        fn main() uses Env, Console {{
            let req = HttpRequest(method:"GET", path:"/private", query:"", headers:{{"authorization":"Bearer fictional-token"}}, body:"")
            let response = handle(req)
        }}
    "#)).unwrap();
    for (args, status) in [
        (&["run"][..], "401"),
        (&["run", "--allow-env", "KRYGO_API_TOKEN"][..], "200"),
    ] {
        let line = project.ok(args);
        let json: serde_json::Value = serde_json::from_str(&line).unwrap();
        assert_eq!(
            json,
            serde_json::json!({"fields":{"status":status},"level":"info","message":"Request handled"})
        );
    }
}

#[test]
fn exact_grants_binary_files_and_log_records_replay_offline() {
    let source = r#"
        import std::bytes
        import std::env
        import std::log
        import std::fs
        fn main() uses Console, FileRead, FileWrite, Env {
            let label=env::get("KRYGO_LABEL").unwrap_or("denied")
            assert(!env::get("KRYGO_OTHER").is_ok())
            assert(!env::get("krygo_label").is_ok())
            assert(!env::get("KRYGO_UNSET").is_ok())
            assert(!env::get("INVALID=KEY").is_ok())
            log::warn("single\nline", {"name":label,"quote":"\""})
            let data=[0,127,128,255]
            print(bytes::write("test.bin",data).unwrap_or(-1))
            assert(!bytes::write("test.bin",[256]).is_ok())
            assert(!bytes::write("../outside.bin",data).is_ok())
            assert(!bytes::read("large.bin").is_ok())
            assert(!fs::read("test.bin").is_ok())
            let result=bytes::read("test.bin").unwrap_or([])
            print(result == data)
            log::error("done", {})
        }
    "#;
    let project = Project::new(source);
    fs::write(project.0.join("large.bin"), vec![0u8; 1_048_577]).unwrap();
    let denied = project.ok(&["run"]);
    assert!(denied.contains("\n-1\nfalse\n"));
    assert!(!project.0.join("test.bin").exists());
    project.fails(&["run", "--allow-env", "*"], "expected --allow-env KEY");
    project.fails(&["run", "--allow-env", "1BAD"], "expected --allow-env KEY");
    project.fails(
        &["run", "--target", "host", "--allow-env", "KRYGO_LABEL"],
        "require --target rust",
    );
    let live = project.ok(&[
        "run",
        "--allow-env",
        "KRYGO_LABEL",
        "--allow-env",
        "KRYGO_UNSET",
        "--allow-read",
        ".",
        "--allow-write",
        ".",
        "--record",
        "io.ktr",
    ]);
    assert_eq!(
        fs::read(project.0.join("test.bin")).unwrap(),
        [0, 127, 128, 255]
    );
    assert_eq!(live.lines().count(), 4);
    assert!(live.contains("\n4\ntrue\n"));
    let record: serde_json::Value = serde_json::from_str(live.lines().next().unwrap()).unwrap();
    assert_eq!(record["level"], "warn");
    assert_eq!(record["message"], "single\nline");
    assert_eq!(record["fields"]["name"], "blue");
    assert_eq!(record["fields"]["quote"], "\"");
    assert!(!project.ok(&["trace", "inspect", "io.ktr"]).contains("blue"));
    project.ok(&["trace", "verify", "io.ktr"]);
    fs::remove_file(project.0.join("test.bin")).unwrap();
    fs::remove_file(project.0.join("large.bin")).unwrap();
    let replay = ["replay", "main.kg", "io.ktr"];
    assert_eq!(project.ok(&replay), live);
    assert!(!project.0.join("test.bin").exists());
    fs::write(
        project.0.join("main.kg"),
        source.replace("KRYGO_LABEL", "OTHER"),
    )
    .unwrap();
    project.fails(&replay, "arguments changed");
}

#[test]
fn cancellation_and_monotonic_deadlines_are_replayable() {
    let source = r#"
        import std::task
        import std::time
        fn check(i:Int)->Option<Int> {
            assert(i < 5)
            if i == 3 {return None}
            return Some(i*i)
        }
        fn timed(i:Int)->Int uses Clock {
            let slept=time::sleep_ms(1)
            if task::cancelled(){return -1}
            return i
        }
        fn slow(i:Int)->Int uses Clock {
            assert_eq(i,1)
            let slept=time::sleep_ms(100)
            assert(task::cancelled())
            return i
        }
        fn main() uses Console, Clock {
            assert(!time::sleep_ms(-1).is_ok())
            assert_eq(task::batch_until([1,2],2,check),Some([1,4]))
            assert_eq(task::batch_until([1,2,3,4,5],2,check),None)
            assert_eq(task::batch_timeout([1,2],2,60000,timed),Ok([1,2]))
            assert(!task::batch_timeout([1],1,0,timed).is_ok())
            assert(!task::batch_timeout([1],1,-1,timed).is_ok())
            assert(!task::batch_timeout([1,2],1,50,slow).is_ok())
            print("completed")
        }
    "#;
    let project = Project::new(source);
    let live = project.ok(&["run", "--record", "tasks.ktr"]);
    let trace = fs::read_to_string(project.0.join("tasks.ktr")).unwrap();
    // On a busy runner the last deadline can expire before the first
    // worker starts. In either case the second slow item must never run.
    let items = trace.matches("task.item\t").count();
    assert!((8..=9).contains(&items));
    assert_eq!(trace.matches("task.deadline\t").count(), items - 4);
    project.ok(&["trace", "verify", "tasks.ktr"]);
    let replay = ["replay", "main.kg", "tasks.ktr"];
    assert_eq!(project.ok(&replay), live);
    fs::write(project.0.join("main.kg"), source.replace("60000", "50000")).unwrap();
    project.fails(&replay, "batch arguments changed");
}
