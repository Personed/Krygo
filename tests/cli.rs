use std::env::{self, consts::EXE_SUFFIX};
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);
struct Project(PathBuf);
impl Project {
    fn new(text: &str) -> Self {
        let dir = env::temp_dir().join(format!(
            "krygo tests {} {}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("main.kg"), text).unwrap();
        Self(dir)
    }
    fn run(&self, args: &[&str], input: &str) -> Output {
        let mut child = Command::new(env!("CARGO_BIN_EXE_krygo"))
            .args(args)
            .current_dir(&self.0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }
    fn ok(&self, args: &[&str]) -> String {
        success(self.run(args, ""))
    }
    fn write(&self, path: &str, s: &str) {
        fs::write(self.0.join(path), s).unwrap();
    }
}
impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn success(output: Output) -> String {
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}
fn failed(output: Output, message: &str) {
    assert!(!output.status.success(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains(message),
        "{output:?}"
    );
}

#[test]
fn new_projects_run_out_of_the_box() {
    let p = Project::new("");
    assert!(p.ok(&["--version"]).contains(env!("CARGO_PKG_VERSION")));
    p.ok(&["new", "a project"]);
    assert!(!p.run(&["new", "a project"], "").status.success());
    let src = "a project/main.kg";
    p.ok(&["check", src]);
    assert_eq!(p.ok(&["run", src]), "Hello, Krygo!\n");
    assert!(p.ok(&["test", src]).contains("1 passed"));
    failed(p.run(&["replay", src], ""), "invalid arguments");
}

#[test]
fn a_built_program_runs_without_the_compiler_or_source() {
    let p = Project::new(include_str!("../examples/podium.kg"));
    let app = format!("podium{EXE_SUFFIX}");
    p.ok(&["build", "-o", &app]);
    fs::remove_file(p.0.join("main.kg")).unwrap();
    let result = Command::new(p.0.join(app))
        .env("PATH", "")
        .output()
        .unwrap();
    assert_eq!(success(result), "Maya earned 600 credits\n");
}

#[test]
fn build_refuses_to_overwrite_a_file() {
    let src = include_str!("../examples/hello.kg");
    let p = Project::new(src);
    assert!(!p.run(&["build", "-o", "main.kg"], "").status.success());
    assert_eq!(fs::read_to_string(p.0.join("main.kg")).unwrap(), src);
}

#[test]
fn recording_replays_stdin_and_time_and_detects_a_regression() {
    let src = include_str!("../examples/session.kg");
    let p = Project::new(src);
    let record = ["run", "--record", "demo.ktr"];
    let replay = ["replay", "main.kg", "demo.ktr"];
    let out = success(p.run(&record, "João\t{42} 🏁\r\n"));
    assert!(out.starts_with("Driver name?\nWelcome, João\t{42} 🏁!\nRegistered at "));
    let result = p.run(&replay, "");
    assert!(String::from_utf8_lossy(&result.stderr).contains("replay verified (5 events)"));
    assert_eq!(out, success(result));
    failed(p.run(&record, ""), "cannot create trace");
    p.write("main.kg", &src.replace("Welcome", "Hello"));
    failed(p.run(&replay, ""), "output mismatch at event 4");
    p.write(
        "main.kg",
        &src.replace("let name = input()", "let name = \"anonymous\""),
    );
    failed(p.run(&replay, ""), "replay mismatch at event 2");
}

#[test]
fn invalid_and_truncated_traces_never_pass() {
    let p = Project::new("fn main() uses Console { print(\"x\") }");
    let app = format!("main{EXE_SUFFIX}");
    p.ok(&["build"]);
    for (trace, error) in [
        ("bad", "invalid or unsupported"),
        ("krygo-trace 1\nout\tzz\n", "invalid text"),
        ("krygo-trace 1\nout\t78\n", "trace ended"),
        (
            "krygo-trace 1\nout\t78\nend\t\nout\t78\n",
            "unexpected data",
        ),
        (
            "krygo-trace 1\nout\t78\nend\t22\n",
            "invalid trace terminator",
        ),
    ] {
        p.write("log.ktr", trace);
        let out = Command::new(p.0.join(&app))
            .current_dir(&p.0)
            .args(["--replay", "log.ktr"])
            .output()
            .unwrap();
        failed(out, error);
    }
}

#[test]
fn pure_tests_run_without_main_and_fail_at_source_position() {
    let p = Project::new("test \"wrong answer\" {\n  assert_eq(2+2, 5)\n}");
    failed(p.run(&["test"], ""), "2:3 assertion failed, 4 != 5");
    failed(p.run(&["run"], ""), "E024");
    p.write("main.kg", include_str!("../examples/fibonacci.kg"));
    assert!(p.ok(&["test"]).contains("2 passed"));
    assert!(p.ok(&["run"]).ends_with("fib(10) = 55\n"));
}

#[test]
fn value_semantics_precedence_and_recursion() {
    let p = Project::new(
        r#"
        struct Point { x: Float, y: Float }
        struct Ship { name: String, pos: Point }
        fn main() uses Console {
            var a=3
            var count=0
            while a>0 { a=a-1 count=count+1 }
            assert_eq(count,3)
            assert_eq(2+3*4,14)
            assert_eq(-8/3,-2)
            assert_eq(-9223372036854775808, -9223372036854775807-1)
            assert_eq(6.0/4.0,1.5)
            assert(true || 1/0==4)
            assert(!false && "a" < "b")
            assert_eq(fact(5),120)
            let s=Ship(pos: Point(x: -1.0, y: 2.5), name: "Íris")
            let copy=s
            assert_eq(s,copy)
            assert_eq(len(copy.name),4)
            let type = "🍉"
            if true { let type = type + str(1) assert_eq(type,"🍉1") }
            print("{{{s.name}}} {s.pos.y} {type}")
            print("a\nb\t\"\\")
        }
        fn fact(n:Int) -> Int {
            if n<=1 {return 1} else if n==2 {return 2} else {return n*fact(n-1)}
        }
    "#,
    );
    assert_eq!(p.ok(&["run"]), "{Íris} 2.5 🍉\na\nb\t\"\\\n");
}

#[test]
fn checked_integer_errors_have_krygo_locations() {
    let p = Project::new("fn main() {\n let x = 9223372036854775807 + 1\n}");
    failed(p.run(&["run"], ""), "2:30 integer overflow");
    p.write("main.kg", "fn main() { let n = 99 / 0 }");
    failed(p.run(&["run"], ""), "division by zero");
}

#[test]
fn check_never_starts_the_backend() {
    let p = Project::new(include_str!("../examples/hello.kg"));
    let out = Command::new(env!("CARGO_BIN_EXE_krygo"))
        .env("RUSTC", "missing-tool")
        .current_dir(&p.0)
        .arg("check")
        .output()
        .unwrap();
    assert_eq!(success(out), "checked main.kg\n");
    p.write("main.kg", "fn main(){print(42)}");
    failed(p.run(&["check"], ""), "main.kg:1:11  error[E040]");
}
