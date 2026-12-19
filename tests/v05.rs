use krygo::{compile, compile_project, Target};

#[test]
fn batches_preserve_checked_effects_and_callback_types() {
    let source = r#"
        import std::task
        fn clock(i:Int)->Int uses Clock{return now_ms()}
        fn pure(i:Int)->Int{return i}
        fn writable(i:Int)->Int uses FileWrite{return i}
        fn serve(i:Int)->Int uses Listen{return i}
        fn console(i:Int)->Int uses Console{return i}
    "#;
    for (call, code) in [
        ("task::try_map([1],2,pure)", "E090"),
        ("task::batch([1],2,writable)", "E090"),
        ("task::batch([1],2,serve)", "E090"),
        ("task::batch([1],2,console)", "E090"),
        ("task::batch([1],2,clock)", "E040"),
        ("task::batch([true],2,pure)", "E030"),
        ("task::batch([1],true,pure)", "E030"),
        ("task::batch([1],pure)", "E054"),
        ("task::batch([1],2,pure(1))", "E090"),
        ("task::try_map([1],2,clock)", "E040"),
    ] {
        let unit = format!("{source} fn f(){{let result={call}}}");
        let error = compile(&unit, Target::Check).unwrap_err();
        assert_eq!(error.code, code, "{call}: {error:?}");
    }
}

#[test]
fn batch_respects_aliases_and_visibility() {
    let source = "import std::task as t import clock as c fn f() uses Clock{ let x:List<Int>=t::batch([1],2,c::read) }";
    let lib = "fn read(n:Int)->Int uses Clock{return n + now_ms()}";
    let e = compile_project("main", source, Target::Check, |_| Ok(lib.into())).unwrap_err();
    assert_eq!(e.code, "E082");
    compile_project("main", source, Target::Check, |_| Ok(format!("pub {lib}"))).unwrap();
}

#[test]
fn navigation_keeps_aliases_variants_and_lexical_scopes_separate() {
    use krygo::{definition_at, Pos};
    let source = r#"import blue as b
import red
fn score()->Int{return 8}
fn use_it(n:Int){
    let answer=b::score()
    let state=b::State::Won
    let values=[answer, n]
    for item in values {let inner=item}
    let local=score()
    // b::score
}"#;
    let lookup = |line: usize, name: &str| {
        let column = source.lines().nth(line - 1).unwrap().find(name).unwrap() + 1;
        definition_at("main", source, &[], line, column, |key| {
            Ok(match key {
                "blue" => "pub fn score()->Int{return 1}\npub enum State {Won,Lost}",
                "red" => "pub fn score()->Int{return 2}",
                _ => unreachable!(),
            }
            .into())
        })
        .unwrap()
    };
    let pos = |file, line, column| Some(Pos { file, line, column });
    assert_eq!(lookup(1, "blue"), pos(1, 1, 1));
    assert_eq!(lookup(5, "score"), pos(1, 1, 8));
    assert_eq!(lookup(6, "State"), pos(1, 2, 10));
    assert_eq!(lookup(6, "Won"), pos(1, 2, 17));
    assert_eq!(lookup(7, "answer"), pos(0, 5, 9));
    assert_eq!(lookup(7, "n]"), pos(0, 4, 11));
    assert_eq!(lookup(8, "item}"), pos(0, 8, 9));
    assert_eq!(lookup(9, "score"), pos(0, 3, 4));
    assert_eq!(lookup(10, "score"), None);
}

#[test]
fn navigation_checks_visibility_and_ambiguity() {
    for (source, code) in [
        ("import one fn f(){one::hide()}", "E082"),
        ("import one import two fn f(){hide()}", "E083"),
    ] {
        let column = source.find("hide").unwrap() + 1;
        let e = krygo::definition_at("main", source, &[], 1, column, |_| {
            Ok(if code == "E082" {
                "fn hide(){}"
            } else {
                "pub fn hide(){}"
            }
            .into())
        })
        .unwrap_err();
        assert_eq!(e.code, code);
    }
}
