use krygo::{compile, Diagnostic, Target};

fn bad(source: &str, code: &str) -> Diagnostic {
    let d = compile(source, Target::Check).expect_err(source);
    assert_eq!(d.code, code, "{source}\n{d:?}");
    d
}

#[test]
fn effects_are_checked_through_calls() {
    let src =
        "fn tick() -> Int uses Clock { return now_ms() }\nfn main() uses Console { print(tick()) }";
    let d = bad(src, "E040");
    assert!(d.message.contains("uses Console, Clock"));
    assert_eq!((d.at.line, d.at.column), (2, 32));
    let fixed = src.replace("uses Console", "uses Console, Clock");
    compile(&fixed, Target::Application).unwrap();
    bad("fn hidden() { if false { print(1) } }", "E040");
    bad("fn main() uses Internet {}", "E023");
    bad("fn main() uses Clock, Clock {}", "E020");
    bad("test \"pure tests\" { let t = now_ms() }", "E040");
}

#[test]
fn returns_are_checked_on_all_paths() {
    bad("fn f(x: Int) -> Int { if x>0 { return x } }", "E031");
    bad("fn f() -> Int { return true }", "E030");
    bad("fn f() -> Int { return 1 return 2 }", "E033");
    bad("fn f() -> String { while true { return \"x\" } }", "E031");
    compile(
        "fn f(x: Bool) -> Int { if x {return 1} else {return 2} }",
        Target::Check,
    )
    .unwrap();
}

#[test]
fn bindings_have_lexical_scope() {
    bad("fn f(){ let a=2 a=3 }", "E035");
    bad("fn f(){ var n=1 n=false }", "E030");
    bad("fn f(){ let a=2 var a=3 }", "E020");
    bad("fn f(){ if true { let inner=1 } let out=inner }", "E032");
    bad("fn f(){ for i in 0..5 {} let x=i }", "E032");
    bad("fn f(a:Int) { a=1 }", "E035");
    bad("fn f(){let n: Float = 1}", "E030");
    bad("fn f(){let x=assert(true)}", "E034");
    compile(
        "fn f(){let n=1 if true {let n=n+1 assert_eq(n,2)}}",
        Target::Check,
    )
    .unwrap();
}

#[test]
fn math_and_logic_are_statically_typed() {
    bad("fn f(){ let x=true+false }", "E051");
    bad("fn f(){ let x=5+0.5 }", "E030");
    bad("fn f(){ let x=!42 }", "E051");
    bad("fn f(){ if 2 {} }", "E030");
    bad("fn f(){ for n in 0..true {} }", "E030");
    bad("fn f(){ let x = 9223372036854775808 }", "E014");
    bad("fn f(){ assert_eq(1,true) }", "E030");
}

#[test]
fn records_are_nominal_and_finite() {
    bad("struct User{ next: User }", "E022");
    bad("struct A{ b:B } struct B{ a:A }", "E022");
    bad("struct U{ x: Int, x: Bool }", "E020");
    bad("struct A{ n:Thing }", "E021");
    bad("struct A{ x:Int } fn f(){let a=A(1)}", "E055");
    bad("struct A{ x:Int } fn f(){let a=A(y:1)}", "E052");
    bad("struct A{ x:Int } fn f(a:A){let s=\"{a.y}\"}", "E052");
    bad("struct A{ x:Int, y:Int } fn f(){let a=A(x:1,x:2)}", "E020");
    bad("struct A{} struct B{} fn f(){assert_eq(A(),B())}", "E030");
    compile(
        "struct A{ b:B } struct B{ ok:Bool } fn f(a:A)->Bool {return a.b.ok}",
        Target::Check,
    )
    .unwrap();
}

#[test]
fn signatures_checked_before_invocation() {
    bad("fn f(x:Int,x:Int) {}", "E020");
    bad("fn print() {}", "E020");
    bad("fn f(){} fn f(){}", "E020");
    bad("fn f(){g()}", "E056");
    bad("fn f(){f(42)}", "E054");
    bad("fn f(){let z=len(s:\"abc\")}", "E055");
    bad("fn main(x:Int){}", "E024");
    bad("fn main()->Int{return 1}", "E024");
    bad("test \"twice\" {} test \"twice\" {}", "E020");
    bad("test \"oops\" {return 0}", "E036");
    assert_eq!(
        compile("fn one()->Int{return 1}", Target::Application)
            .unwrap_err()
            .code,
        "E024"
    );
    assert_eq!(
        compile("fn main(){}", Target::Tests).unwrap_err().code,
        "E025"
    );
}

#[test]
fn diagnostics_are_located_in_the_original_text() {
    let src = "fn demo() {\n    let x = \"á🦀\" @\n}";
    let d = bad(src, "E003");
    assert_eq!(d.render("demo.kg",src),"demo.kg:2:18  error[E003] unexpected character '@'\n2 |     let x = \"á🦀\" @\n  |                  ^");
    bad("fn main(){ let a=\"oops", "E001");
    bad("fn main(){ let s=\"\\x\" }", "E002");
    bad("fn main(){let s=\"{1+2}\"}", "E053");
    bad("fn main(){let s=\"}\"}", "E053");
    bad("fn main(){let s=\"{}\"}", "E053");
    bad("fn main(){", "E011");
    bad("fn main(){let if=true}", "E012");
    bad("fn f(){let x= }", "E015");
    bad("fn f(){ @ }", "E003");
}

#[test]
fn nested_input_is_bounded() {
    let source = format!("fn f(){{let x={}1{} }}", "(".repeat(2000), ")".repeat(2000));
    bad(&source, "E013");
    bad(&format!("fn f(){{let x={}1 }}", "1+".repeat(1000)), "E013");
}

#[test]
fn examples_pass_static_checks() {
    for src in [
        include_str!("../examples/hello.kg"),
        include_str!("../examples/fibonacci.kg"),
        include_str!("../examples/podium.kg"),
        include_str!("../examples/session.kg"),
    ] {
        assert_eq!(compile(src, Target::Check).unwrap(), "");
        compile(src, Target::Application).unwrap();
    }
}

#[test]
fn truncated_programs_are_diagnostics_instead_of_panics() {
    for src in [
        include_str!("../examples/podium.kg"),
        include_str!("../examples/session.kg"),
    ] {
        for (i, _) in src.char_indices() {
            let _ = compile(&src[..i], Target::Application);
        }
    }
}

#[test]
fn rust_sources_follow_transitive_standard_imports() {
    let minimal = compile("fn main() {}", Target::Application).unwrap();
    for symbol in [
        "enum Data_Json",
        "struct Data_HttpRequest",
        "struct Data_HttpReply",
        "struct Data_HttpResponse",
        "struct JsonReader",
        "fn fs_read(",
        "fn http_transfer(",
        "fn serve(",
        "struct Deadline",
        "enum Connection",
    ] {
        assert!(!minimal.contains(symbol), "{symbol}");
    }
    for symbol in ["fn grant_root(", "fn http_origin(", "fn configure("] {
        assert!(minimal.contains(symbol), "{symbol}");
    }
    assert!(minimal.contains("const ENV_GRANTS: bool = false;"));
    assert!(!minimal.contains("fn request_origin("));
    let app = krygo::compile_project("", "import lib fn main() { lib::go() }", Target::Application, |path| {
        Ok(match path {
            "lib" => "import helper pub fn go() { helper::run() }",
            "helper" => "import std::json as j import std::http as h import std::fs as f import std::env pub fn run() { assert(j::parse(\"null\").is_ok()) }",
            _ => panic!("unexpected module {path}"),
        }.into())
    }).unwrap();
    for symbol in [
        "const ENV_GRANTS: bool = true;",
        "fn request_origin(",
        "enum Data_Json",
        "struct Data_HttpRequest",
        "struct Data_HttpReply",
        "struct Data_HttpResponse",
        "struct JsonReader",
        "fn fs_read(",
        "fn http_transfer(",
        "fn serve(",
        "struct Deadline",
        "enum Connection",
    ] {
        assert!(app.contains(symbol), "{symbol}");
    }
}

#[test]
fn bounded_inlining_and_fused_lookups_are_selected_from_checked_ir() {
    let code = compile(
        r#"
        fn tiny(n:Int)->Int {if n<1 {return 3} return tiny(n-1)+tiny(n-1)}
        fn nested(n:Int)->Int {if n<1 {return nested(n-1)} return nested(n-2)}
        fn single(n:Int)->Int {if n<1 {return 1} return single(n-1)}
        fn noisy(n:Int)->Int uses Console {if n<1 {return n} return noisy(n-1)+noisy(n-1)}
        fn key()->Int {return 1}
        fn main() {
            var m={1:1}
            m=put(m,1,m[1].unwrap_or(9)+2)
            m=put(m,2,m[1].unwrap_or(9)+2)
            m=put(m,key(),m[key()].unwrap_or(9)+2)
        }"#,
        Target::Application,
    )
    .unwrap();
    assert!(code.contains("fn descend_tiny("));
    assert!(!code.contains("fn descend_nested("));
    assert!(code.contains("fn inline_5_tiny("));
    assert!(!code.contains("fn inline_6_tiny("));
    assert!(!code.contains("inline_1_single"));
    assert!(!code.contains("inline_1_noisy"));
    assert_eq!(code.matches("v_m.entry(key)").count(), 1);
    assert_eq!(code.matches("v_m.insert(key,item)").count(), 2);
}

#[test]
fn worker_trace_support_follows_transitive_task_imports() {
    let code = compile(
        "fn accepts(t: Task<Int>) {} fn main(){}",
        Target::Application,
    )
    .unwrap();
    assert!(code.contains("const TASK_TRACES: bool = false;"));
    let other=krygo::compile_project("","import work fn main(){ work::go() }",Target::Application,|_| {
        Ok("import std::task as t fn id(x:Int)->Int{return x} pub fn go(){ let r=t::map([1],id) }".into())
    }).unwrap();
    assert!(other.contains("const TASK_TRACES: bool = true;"));
}

#[test]
fn last_element_scalar_replacement_requires_a_non_escaping_binding() {
    let code = compile(
        r#"
        fn last(xs:List<Int>)->Int {return xs[len(xs)-1].unwrap_or(1)}
        fn use_tail(n:Int)->Int {
            var data:List<Int>=[]
            for i in 0..n {data=push(data,last(data)+i)}
            return last(data)
        }
        fn escape()->List<Int> {
            var saved:List<Int>=[]
            for i in 0..8 {saved=push(saved,i+1)}
            return saved
        }
        fn main() {
            var old:List<Int>=[]
            old=push(old,4)
            let snap=old
            old=push(old,5)
            assert_eq(last(snap),4)
            assert_eq(last(old),5)
        }
        "#,
        Target::Application,
    )
    .unwrap();
    assert!(code.contains("let mut v_data: Option::<i64>"));
    assert!(code.contains("let mut v_saved: Vec::<i64>"));
    assert!(code.contains("let mut v_old: Vec::<i64>"));
    assert!(code.contains("&mut v_saved, |v_i|"));
    assert!(!code.contains("fn spawn_task"));
}

#[test]
fn pointwise_fusion_rejects_cross_index_reads_and_observable_mutations() {
    let app = include_str!("../benchmarks/host/list.kg");
    let fused = |s: &str| {
        compile(s, Target::Application)
            .unwrap()
            .contains("folded.and_then")
    };
    assert!(fused(app));
    assert!(!fused(&app.replace(
        "laps[i].unwrap_or(0) + 5",
        "laps[i-1].unwrap_or(0) + 5"
    )));
    assert!(!fused(
        &app.replace("print(total)", "print(total) print(len(original))")
    ));
    assert!(!fused(&app.replace(
        "print(total)",
        "print(total) print(laps[1].unwrap_or(0))"
    )));
    assert!(!fused(&app.replace("set(laps, i,", "set(laps, 0,")));
    assert!(!fused(
        &app.replace("let adjusted =", "print(i) let adjusted =")
    ));
}

#[test]
fn colliding_names_keep_their_original_spelling_and_visibility() {
    let load = |path: &str| {
        Ok(match path {
            "one" => "pub struct Item { n:Int } fn _helper() {}",
            "two" => "struct Item { n:Int } pub fn _helper() {}",
            _ => panic!("unexpected module {path}"),
        }
        .to_owned())
    };
    let imports = "import one as a import two as b";
    let symbols = krygo::project_symbols("", imports, &[], load).unwrap();
    let names: Vec<_> = symbols
        .iter()
        .map(|s| (s.at.file, s.name.as_str(), s.public))
        .collect();
    assert_eq!(
        names,
        [
            (1, "Item", true),
            (1, "_helper", false),
            (2, "Item", false),
            (2, "_helper", true)
        ]
    );
    let check =
        |body: &str| krygo::compile_project("", &format!("{imports} {body}"), Target::Check, load);
    check("fn use_it(x:a::Item){ b::_helper() }").unwrap();
    for body in ["fn f(x:b::Item) {}", "fn f(){ a::_helper() }"] {
        assert_eq!(check(body).err().unwrap().code, "E082");
    }
}

#[test]
fn map_iteration_only_reuses_a_known_current_entry() {
    let paired = |rhs: &str| {
        let src = format!("fn main() {{ var m={{1:9,2:7}} var x=0 for k in m {{ {rhs} }} }}");
        compile(&src, Target::Application)
            .unwrap()
            .contains("in v_m.iter()")
    };
    assert!(paired("x=x*10 + m[k].unwrap_or(x)"));
    assert!(!paired("x=x + m[k+1].unwrap_or(1)"));
    assert!(!paired("x=x + m[k].unwrap_or(1/0)"));
    assert!(!paired("m=remove(m,k)"));
    assert!(!paired("m=remove(m,k) x=x+m[k].unwrap_or(0)"));
}

#[test]
fn loop_specializations_require_a_proven_bound_and_no_other_effects() {
    let emits = |s: &str, pat: &str| compile(s, Target::Application).unwrap().contains(pat);
    let scan = "fn f(n:Int)->Int {var d=3 while d*d<=n && n%d!=0 {d=d+2} return d} fn main(){}";
    let optimized = "v_d=divisor_scan(";
    assert!(emits(scan, optimized));
    for changed in [
        scan.replace("var d=3", "var d=0"),
        scan.replace("d=d+2", "d=d-1"),
        scan.replace("n%d", "d%n"),
        scan.replace("d=d+2", "let x=1 d=d+2"),
        scan.replace("n%d", "(n+1)%d"),
    ] {
        assert!(!emits(&changed, optimized));
    }
    let map="fn main(){var m:Map<Int,Int>={} for i in 0..30 {let k=i%5 m=put(m,k,m[k].unwrap_or(5)+i)}}";
    assert!(emits(map, "let mut bins="));
    for changed in [
        map.replace("i%5", "i%50000"),
        map.replace("+i", "+len(m)"),
        map.replace("i%5", "i"),
        map.replace("={}", "={1:7}"),
    ] {
        assert!(!emits(&changed, "let mut bins="));
    }
    let split = r#"fn main(){let line="a-b" let fields=split(line,"-") let first=fields[0].unwrap_or("") assert_eq(first,"a")}"#;
    assert!(emits(split, "fields.next()"));
    assert!(!emits(
        &split.replace(
            "assert_eq(first",
            "assert_eq(len(fields),2) assert_eq(first"
        ),
        "fields.next()"
    ));
    assert!(!emits(
        &split.replace("fields[0]", "fields[1]"),
        "fields.next()"
    ));
}

#[test]
fn stream_only_total_producers_and_dead_snapshots() {
    let src = include_str!("../benchmarks/host/list.kg");
    let streams = |s: &str| {
        compile(s, Target::Application)
            .unwrap()
            .contains(".map(move |v_i|")
    };
    assert!(streams(src));
    for replacement in ["i * 9223372036854775807 % 7", "i % 0", "i + n", "i - 1"] {
        assert!(!streams(&src.replace("i * 7919 % 60001", replacement)));
    }
    assert!(!streams(
        &src.replace("print(total)", "print(total) print(len(original))")
    ));
    assert!(!streams(&src.replace("record(4096)", "record(0)")));
    assert!(!streams(&src.replace("record(4096)", "record(1+2)")));
}

#[test]
fn range_proofs_exclude_reassigned_state_and_fallible_sums() {
    let race = include_str!("../benchmarks/race/main.kg");
    let narrow = |s: &str| {
        compile(s, Target::Application)
            .unwrap()
            .contains("let mut ahead = (v_pace as u32")
    };
    assert!(narrow(race));
    assert!(!narrow(
        &race.replace("total = total + 3", "pace = pace + 3")
    ));
    assert!(!narrow(&race.replace("1000003", "4294967295")));
    assert!(!narrow(&race.replace("37 + i", "65536 + i")));
    assert!(!narrow(&race.replace("0..rounds", "1..rounds")));
    let src = include_str!("../benchmarks/host/inspect.kg");
    let carries = |s: &str| {
        compile(s, Target::Application)
            .unwrap()
            .contains("let mut residue_")
    };
    assert!(carries(src));
    assert!(!carries(&src.replace("7919", "9223372036854775807")));
    assert!(!carries(&src.replace("60000 +", "9223372036854775807 +")));
}

#[test]
fn moving_an_owned_payload_requires_its_last_use_in_the_same_arm() {
    let src = r#"fn main() uses Console {
        let result:Option<String>=Some("new")
        var out="old"
        match result {
            Some(msg) => {out=msg print(out)}
            None => {}
        }
    }"#;
    let moves = |s: &str| {
        compile(s, Target::Application)
            .unwrap()
            .contains("v_out = v_msg;")
    };
    assert!(moves(src));
    assert!(!moves(&src.replace("print(out)", "print(msg)")));
    assert!(!moves(&src.replace("out=msg", "for i in 0..2 {out=msg}")));
}

#[test]
fn rust_only_embeds_input_and_standard_helpers_when_needed() {
    let output = compile(
        r#"fn main() uses Console { print("hello") }"#,
        Target::Application,
    )
    .unwrap();
    for helper in [
        "fn read_line(",
        "fn with_input<",
        "fn math_min(",
        "fn text_upper(",
    ] {
        assert!(!output.contains(helper), "{helper}");
    }
    let reader = compile(
        "fn main() uses Console { print(input()) }",
        Target::Application,
    )
    .unwrap();
    assert!(reader.contains("fn read_line("));
    let imported = krygo::compile_project(
        "",
        "import helper fn main(){ helper::go() }",
        Target::Application,
        |_| {
            Ok(r#"import std::text as t import std::math as m
            pub fn go(){assert_eq(t::upper("a"),"A") assert_eq(m::min(1,2),1)}"#
                .into())
        },
    )
    .unwrap();
    assert!(imported.contains("fn text_upper("));
    assert!(imported.contains("fn math_min("));
    assert!(!imported.contains("fn read_line("));
}
