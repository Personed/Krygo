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

#[test]
fn generic_enums_and_collections_reach_native_code() {
    let p = Project::new(include_str!("../examples/collections.kg"));
    assert!(p.ok(&["test"]).ends_with("3 passed\n"));
    assert_eq!(
        p.ok(&["run"]),
        "Gabriel — 1500\nLucas — 1200\nLucas improved from 1200 to 1350\n"
    );
}

#[test]
fn collections_preserve_values_and_order() {
    let p = Project::new(
        r#"
        fn nth<T>(xs:List<T>, i:Int) -> Option<T> {
            let item=xs[i]?
            return Some(item)
        }
        fn lookup<V>(m: Map<String,V>, key:String) -> Option<V>{ return m[key] }
        fn main() uses Console {
            let words=["a"; 3]
            let other=set(words,1,"b").unwrap_or(words)
            assert_eq(words[1],Some("a"))
            assert_eq(other[1],Some("b"))
            assert_eq(words[9223372036854775807],None)
            let empty:[Int;0]=[]
            assert_eq(empty[-1],None)
            let list:List<Int>=[]
            var items=push(list,10)
            items=items.push(20)
            assert_eq(items,[10,20])
            assert_eq(len(list),0)
            assert_eq(nth(items,1),Some(20))
            assert_eq(nth(items,-1),None)
            assert_eq(set(items, 1, 99), Some([10,99]))
            let index:Map<String,List<Int>>={"z":[0], "a":[], "z":items}
            assert_eq(lookup(index,"z"),Some([10,20]))
            assert_eq(lookup(index,"x"),None)
            assert_eq(keys(index),["a","z"])
            assert(index.contains("z"))
            assert(contains(items,20))
            assert_eq(values(index),[[],[10,20]])
            let m=remove(index,"a")
            assert_eq(len(m),1)
            assert_eq(len(index),2)
            let b={true:1, false:2}
            assert_eq(keys(b),[false,true])
            for key in index {print(key)}
            var sum=0
            for item in other {sum=sum+len(item)}
            assert_eq(sum,3)
        }
    "#,
    );
    assert_eq!(p.ok(&["run"]), "a\nz\n");
}

#[test]
fn explicit_types_variants_and_qualification() {
    let p = Project::new(
        r#"
        enum One<T> { Yes(T), No }
        enum Two { Yes, No }
        struct Boxed<T>{item:T}
        fn pass<T>(item:T)->T {return item}
        fn select<T>(a: One<T>, b:T) -> T {
            return match a { One::Yes(v)=>v, One::No=>b }
        }
        fn main(){
            let a=One::Yes<Int>(1)
            let b:One<Int>=No
            let c=Two::Yes
            let d:Result<Boxed<String>,Int>=Ok(Boxed(item:"name"))
            let box=Boxed<List<Int>>(item:[])
            assert_eq(len(box.item),0)
            assert_eq(select(a,9),1)
            assert_eq(select(b,9),9)
            assert_eq(pass<Two>(c),Two::Yes)
            assert_eq(pass(d),Result::Ok(Boxed(item:"name")))
            let after=match c {Yes=>true, _=>false}
            assert(after)
        }
    "#,
    );
    assert_eq!(p.ok(&["run"]), "");
}

#[test]
fn effect_order_and_single_evaluation_are_preserved() {
    let p = Project::new(
        r#"
        fn main() uses Console {
            let a=[input();3]
            let m={input():input(), input():input()}
            let missing=match m[input()] {Some(value)=>value,None=>"missing"}
            print(missing)
            var v=[input()]
            v=push(v,input())
            print(v[1].unwrap_or(""))
            for x in a { print(x) }
        }
    "#,
    );
    let live = success(p.run(
        &["run", "--record", "ordered.ktr"],
        "A\nkey\nold\nkey\nnew\nkey\nB\nC\n",
    ));
    assert_eq!(live, "new\nC\nA\nA\nA\n");
    assert_eq!(p.ok(&["replay", "main.kg", "ordered.ktr"]), live);
}

#[test]
fn diagnostics_reference_the_imported_file() {
    let p = Project::new("import lib fn main() {run()}");
    p.write("lib.kg", "pub fn run(){\n    let values=[42, false]\n}");
    failed(p.run(&["check"], ""), "lib.kg:2:21");
    p.write("lib.kg", "pub fn run(){} test \"library\" {assert(true)}");
    assert!(p.ok(&["test"]).contains("1 passed"));
}

fn vertice() -> Project {
    let p = Project::new(include_str!("../examples/vertice/main.kg"));
    p.write(
        "calendar.kg",
        include_str!("../examples/vertice/calendar.kg"),
    );
    p.write(
        "championship.kg",
        include_str!("../examples/vertice/championship.kg"),
    );
    p.write(
        "commands.kg",
        include_str!("../examples/vertice/commands.kg"),
    );
    p
}

#[test]
fn championship_runs_the_project_tests_and_replays_a_whole_season() {
    let p = vertice();
    assert!(p.ok(&["test"]).ends_with("8 passed\n"));
    let live = success(p.run(
        &["run", "--record", "cup.ktr"],
        include_str!("../examples/vertice/season.txt"),
    ));
    for expected in [
        "bot0 | Rafa | carro 3",
        "1º | bot0 | Rafa | 43 pts",
        "1º | me | Você | 68 pts",
        "Melhor classificação 1º",
        "Campeão | Você",
        "Saldo final | 13350 créditos",
    ] {
        assert!(live.contains(expected), "{live}");
    }
    assert_eq!(live, p.ok(&["replay", "main.kg", "cup.ktr"]));
}

#[test]
fn championship_journal_resumes_and_rejects_reused_ids() {
    let p = vertice();
    let grid = "me,bot0,bot1,bot2,bot3,bot4,bot5,bot6";
    let prefix=success(p.run(&["run"],&format!("start 0 0 7\nrace 0 not-a-race 6 5000 {grid}\nrace 0 once 0 51000 {grid}\ntable 0\nsave\nend\n")));
    let journal = prefix
        .split_once("BEGIN VERTICE 1\n")
        .unwrap()
        .1
        .split_once("END VERTICE 1\n")
        .unwrap()
        .0;
    assert_eq!(journal.lines().count(), 2);
    assert!(!journal.contains("not-a-race"));
    let resumed = success(p.run(
        &["run"],
        &format!("{journal}race 0 once 6 52000 {grid}\nrace 0 next 6 53000 {grid}\nend\n"),
    ));
    assert!(resumed.contains("Etapa já paga"));
    assert!(resumed.contains("etapas 2/3"));
    assert!(resumed.ends_with("Saldo final | 10000 créditos\n"));
}

#[test]
fn key_bounds_allow_generic_maps_and_rebinding_preserves_order() {
    let p = Project::new(
        r#"
        struct Registry<K: Key,V>{ items:Map<K,V> }
        fn lookup<K: Key,V>(r: Registry<K,V>, id:K)->Option<V>{
            return r.items[id]
        }
        fn swap_value<K:Key,V>(xs:Map<K,V>,key:K,v:V)->Map<K,V>{
            return put(xs,key,v)
        }
        fn main(){
            var scores={"Ada":1}
            let snapshot=scores
            scores=put(scores,"Ada",scores["Ada"].unwrap_or(0)+1)
            assert_eq(lookup(Registry(items:scores),"Ada"),Some(2))
            assert_eq(snapshot["Ada"],Some(1))
            scores=remove(scores,keys(scores)[0].unwrap_or(""))
            assert_eq(len(scores),0)
            assert_eq(swap_value({true:"yes"},false,"no")[false],Some("no"))
            let m:Registry<Int,String>=Registry(items:{})
            assert_eq(lookup(m,2),None)
            var xs=[1]
            xs=push(xs,xs[0].unwrap_or(0)+1)
            assert_eq(xs,[1,2])
        }
    "#,
    );
    assert_eq!(p.ok(&["run"]), "");
}

#[path = "cli/standard.rs"]
mod standard;

#[path = "cli/v04.rs"]
mod v04;

#[path = "cli/v05.rs"]
mod v05;

#[path = "cli/v06.rs"]
mod v06;

#[path = "cli/v09.rs"]
mod v09;

#[path = "cli/edits.rs"]
mod edits;

#[path = "cli/optimize.rs"]
mod optimize;
#[path = "cli/tools.rs"]
mod tools;
