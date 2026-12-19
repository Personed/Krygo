use super::*;

#[test]
fn bounded_nested_tasks_keep_order_and_join_more_than_once() {
    let p = Project::new(
        r#"
        import std::task as t
        import workers as work
        fn id<T>(x:T)->T{return x}
        fn child(n:Int)->Int{return t::join(t::spawn(work::square(n)))}
        fn batch(a:List<Int>)->List<Int>{return t::map(a,child)}
        test "nested" {
            var numbers:List<Int>=[]
            for i in 0..160 {numbers=push(numbers,i)}
            let result:Task<List<Int>>=t::spawn(batch(numbers))
            let copy=result
            numbers=[]
            let output=t::join(result)
            assert_eq(output,t::join(copy))
            assert_eq(len(output),160)
            for i in 0..160 {assert_eq(output[i],Some(i*i))}
            assert_eq(t::join(t::spawn(id("value"))),"value")
            let empty:Task<List<String>>=t::spawn(id([]))
            assert_eq(t::join(empty),[])
        }"#,
    );
    p.write("workers.kg", "pub fn square(n:Int)->Int{return n*n}");
    assert!(p.ok(&["test"]).contains("1 passed"));
}

#[test]
fn spawn_evaluates_arguments_on_the_caller_once_and_in_order() {
    let p = Project::new(
        r#"
        import std::task
        fn join_text(a:String,b:String)->String{return a+"-"+b}
        fn main() uses Console {
            let a=task::spawn(join_text(input(),input()))
            let b=task::spawn(join_text(input(),input()))
            print(task::join(b))
            print(task::join(a))
            print(task::join(b))
        }"#,
    );
    let live = success(p.run(
        &["run", "--record", "parallel.ktr"],
        "one\ntwo\nthree\nfour\n",
    ));
    assert_eq!(live, "three-four\none-two\nthree-four\n");
    assert_eq!(live, p.ok(&["replay", "main.kg", "parallel.ktr"]));
    let log = fs::read_to_string(p.0.join("parallel.ktr")).unwrap();
    assert_eq!(log.lines().filter(|s| s.starts_with("in\t")).count(), 4);
}

#[test]
fn formatter_checks_before_writing_and_ignores_cache() {
    let original = "fn main(){let a=1+2}";
    let p = Project::new(original);
    fs::create_dir(p.0.join(".krygo")).unwrap();
    p.write(".krygo/cache.kg", "broken");
    p.write("module.kg", "fn bad(");
    failed(p.run(&["fmt"], ""), "module.kg");
    assert_eq!(fs::read_to_string(p.0.join("main.kg")).unwrap(), original);
    p.write("module.kg", "pub fn double(n:Int)->Int{return n*2}");
    assert!(!p.run(&["fmt", "--check"], "").status.success());
    assert_eq!(fs::read_to_string(p.0.join("main.kg")).unwrap(), original);
    assert_eq!(
        success(p.run(&["fmt", "--stdin"], original)),
        "fn main() {\n    let a = 1 + 2\n}\n"
    );
    p.ok(&["fmt", "."]);
    assert_eq!(p.ok(&["fmt", "--check"]), "");
    assert_eq!(
        fs::read_to_string(p.0.join(".krygo/cache.kg")).unwrap(),
        "broken"
    );
    p.ok(&["run"]);
}

#[test]
fn editor_diagnostics_use_the_unsaved_source_and_report_dependency_locations() {
    let p = Project::new("fn main(){}");
    let args = ["check", "--stdin", "main.kg", "--json"];
    let r = p.run(&args, "fn f(){print(\"Olá\")} ");
    assert_eq!(r.status.code(), Some(1));
    let msg = String::from_utf8(r.stdout).unwrap();
    assert!(
        msg.starts_with(r#"{"ok":false,"file":"main.kg","line":1,"column":8,"code":"E040""#),
        "{msg}"
    );
    p.write("other.kg", "fn f(){let a=999+false}");
    let other = p.run(&args, "import other");
    assert!(String::from_utf8_lossy(&other.stdout).contains("other.kg"));
    assert_eq!(p.ok(&["check", "--json"]), "{\"ok\":true}\n");
}

#[test]
fn listen_is_distinct_from_network_and_checks_the_requested_address() {
    let p = Project::new(include_str!("../../examples/server.kg"));
    let denied = p.ok(&[
        "run",
        "--allow-net",
        "http://127.0.0.1:8080",
        "--allow-listen",
        "127.0.0.1:0",
    ]);
    assert!(denied.contains("Listen denied"));
    failed(
        p.run(&["run", "--allow-listen", "localhost:8080"], ""),
        "expected --allow-listen",
    );
    p.write(
        "main.kg",
        r#"import std::http
        fn handler(req:HttpRequest)->HttpResponse{return HttpResponse(status:200,body:"ok")}
        fn main() uses Listen {assert(!http::serve("127.0.0.1:0",-1,handler).is_ok())}"#,
    );
    p.ok(&["run", "--allow-listen", "127.0.0.1:0"]);
}
