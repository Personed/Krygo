use krygo::{compile, compile_project, format_source, Target};

fn rejects(source: &str, code: &str) {
    let e = compile(source, Target::Check).unwrap_err();
    assert_eq!(e.code, code, "{source}: {e:?}");
}

#[test]
fn task_boundaries_are_checked_before_codegen() {
    let prelude="import std::task fn pure(n:Int)->Int{return n} fn clock(n:Int)->Int uses Clock {return now_ms()}";
    for (body, code) in [
        ("let t=task::spawn(clock(1))", "E090"),
        ("let t=task::spawn(1+1)", "E090"),
        ("let t=task::join(1)", "E090"),
        ("let t=Task<Int>()", "E090"),
        ("let t=task::map([1],clock)", "E090"),
        ("let t=task::map([true],pure)", "E030"),
        ("let t=task::map([1],pure(1))", "E090"),
        ("let t:Task<Bool>=task::spawn(pure(1))", "E030"),
        ("let t=task::spawn<Int>(pure(1))", "E060"),
        ("let t=task::join()", "E054"),
    ] {
        rejects(&format!("{prelude} fn f() uses Clock {{{body}}}"), code)
    }
    rejects(
        "import std::task fn unit(){} fn f(){let t=task::spawn(unit())}",
        "E090",
    );
    rejects(
        "import std::task fn f()->Task<Int>{return task::spawn(now_ms())}",
        "E040",
    );
}

#[test]
fn parallel_workers_obey_module_visibility() {
    let source="import calc as c import std::task as t test \"map\" {let s=t::map([1,2],c::square) assert_eq(s,[1,4])}";
    let lib = "fn square(n:Int)->Int{return n*n}";
    let e = compile_project("main", source, Target::Check, |_| Ok(lib.into())).unwrap_err();
    assert_eq!(e.code, "E082");
    compile_project("main", source, Target::Tests, |_| Ok(format!("pub {lib}"))).unwrap();
}

#[test]
fn server_propagates_handler_effects_and_requires_listen() {
    let base = r#"import std::http
        fn route(req: HttpRequest) -> HttpReply uses Clock {
            return http::text(200,str(now_ms()))
        }
        fn f() uses EFFECTS {let r=http::serve("127.0.0.1:0",1,route)}"#;
    for effect in ["Listen", "Network,Clock"] {
        rejects(&base.replace("EFFECTS", effect), "E040")
    }
    compile(&base.replace("EFFECTS", "Listen,Clock"), Target::Check).unwrap();
    rejects(
        &base
            .replace("EFFECTS", "Listen,Clock")
            .replace("req: HttpRequest", "req: Int"),
        "E091",
    );
    rejects(
        &base
            .replace("EFFECTS", "Listen,Clock")
            .replace("uses Clock", "uses Listen,Clock"),
        "E091",
    );
    rejects(
        "import std::http test \"server\" {let n=http::serve(\"x\",1,f)}",
        "E040",
    );
}

#[test]
fn server_control_is_selected_by_callback_effects_not_main_effects() {
    let source = r#"import std::http
        fn plain(req:HttpRequest)->HttpReply{return http::text(200,req.path)}
        fn stop()->Bool uses Clock{return http::shutdown()}
        fn controlled(req:HttpRequest)->HttpReply uses Clock {
            assert(stop())
            return http::text(200,req.path)
        }
        fn main() uses Listen,Clock {
            let a=http::serve("127.0.0.1:0",1,plain)
            let b=http::serve_keep_alive("127.0.0.1:0",0,controlled)
        }"#;
    let generated = compile(source, Target::Application).unwrap();
    assert!(generated.contains("Handler::Once(|ctx,req|function_plain(ctx,req).into()),false)"));
    assert!(generated
        .contains("Handler::Persistent(|ctx,req|function_controlled(ctx,req).into()),true)"));
}

#[test]
fn formatter_preserves_escapes_comments_and_type_boundaries() {
    let source = r#"// header
import std::task as t
fn id<T>(x:T)->T{return x}
fn main( ){let xs:List<List<Int>>=[[1,-2]] // inner scores
let s="A//B \"quoted\" 🏁" if 2>=1{let y=id<Int>(-3)}else{let y=0}}"#;
    let text = format_source(source).unwrap();
    assert_eq!(
        text,
        r#"// header
import std::task as t

fn id<T>(x: T) -> T {
    return x
}

fn main() {
    let xs: List<List<Int>> = [[1, -2]] // inner scores
    let s = "A//B \"quoted\" 🏁"
    if 2 >= 1 {
        let y = id<Int>(-3)
    } else {
        let y = 0
    }
}
"#
    );
    assert_eq!(format_source(&text).unwrap(), text);
    compile(&text, Target::Application).unwrap();
}

#[test]
fn formatting_reparses_and_stabilizes() {
    for source in [
        "fn a(){// hi\n// other\n}\n//tail",
        "struct S<T>{items:Map<String,List<T>>,size:Int} enum E{A,B(Int)}",
        "fn f(x:Bool)->Int{return match x{true=>-1,false=>2}}",
        "fn g(){let x=1;let y=[x;2] let z=y[0]?}",
        "fn f(){let m:Map<String,Int>={\"x\":2} for k in m{let x=m[k]}}",
        "fn f(){ let n = // label\n - 1 }",
        "fn edge(){let n=-9223372036854775808}",
        include_str!("../examples/vertice/api.kg"),
        include_str!("../examples/tasks.kg"),
    ] {
        let formatted = format_source(source).unwrap();
        assert_eq!(format_source(&formatted).unwrap(), formatted, "{source}");
    }
    assert!(format_source("fn f( {").is_err());
}
