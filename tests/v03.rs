use krygo::{compile, compile_package, compile_project, Target};

fn rejects(source: &str, code: &str) {
    let e = compile(source, Target::Check).unwrap_err();
    assert_eq!(e.code, code, "{source}: {e:?}");
}
#[test]
fn standard_imports_are_virtual_and_scoped() {
    compile_project(
        "main",
        r#"
        import std::json as j
        import std::text
        fn main(){ let data=j::parse(text::lower("TRUE")) assert_eq(data,Ok(Json::Bool(true))) }
    "#,
        Target::Application,
        |_| panic!("unexpected disk access"),
    )
    .unwrap();
    rejects("import std::unknown", "E080");
    rejects("import std::json as j import std::fs as j", "E080");
    rejects("import std::fs import std::fs as f", "E080");
    rejects("fn f(){let a=json::parse(\"0\")}", "E056");
    rejects("import std::json fn f(){let a=json::eval(\"0\")}", "E056");
    rejects(
        "import std::json as j fn f(){let a=json::parse(\"0\")}",
        "E056",
    );
    rejects("import std::http fn f(){let a=http::get()}", "E054");
    rejects(
        "import std::text fn f(){let a=text::join([1],\",\")}",
        "E030",
    );
    rejects(
        "import std::json fn f(){let a=json::parse<Int>(\"0\")}",
        "E060",
    );
    rejects(
        "import std::json fn f(){let a=json::parse(text:\"0\")}",
        "E055",
    );
    rejects("fn f(){let a=Json::Object({1:Json::Null})}", "E030");
    rejects(
        "fn f(a: Json)->Bool{return match a {Json::Null=>true}}",
        "E067",
    );
}

#[test]
fn permissions_are_checked_through_calls_and_in_pure_tests() {
    for (call, effect) in [
        (r#"fs::read("a")"#, "FileRead"),
        (r#"fs::exists("a")"#, "FileRead"),
        (r#"fs::write("a","b")"#, "FileWrite"),
        (r#"fs::create("a","b")"#, "FileWrite"),
        (r#"http::get("url")"#, "Network"),
        (r#"http::post("url","body")"#, "Network"),
    ] {
        let unit =
            format!("import std::fs import std::http fn work() uses {effect} {{let value={call}}}");
        compile(&unit, Target::Check).unwrap();
        for body in [
            "test \"pure\" {work()}",
            "fn caller() uses Console {work()}",
        ] {
            let e = compile(&format!("{unit} {body}"), Target::Check).unwrap_err();
            assert_eq!(e.code, "E040");
            assert!(e.message.contains(effect));
        }
        rejects(
            &format!("import std::fs import std::http fn f(){{let value={call}}}"),
            "E040",
        );
    }
    rejects(
        "import std::fs fn f() uses FileWrite {let value=fs::read(\"a\")}",
        "E040",
    );
    rejects(
        "import std::http fn f() uses Network {let r=http::get(\"x\")?}",
        "E069",
    );
}

#[test]
fn modules_hide_private_members_and_reject_ambiguous_open_imports() {
    let lib =
        "pub fn value()->Int{return helper()} fn helper()->Int{return 1} pub struct Point{x:Int}";
    for (source, code) in [
        ("import a as x fn f(){let n=x::helper()}", "E082"),
        ("import a as x fn f(){let n=value()}", "E082"),
        ("import a as x fn f(p:Point){}", "E082"),
        ("import a import b fn f(){let n=value()}", "E083"),
        ("import a import b fn f(p:Point){}", "E083"),
        ("import a as x import b as x", "E080"),
        ("import nested::a as x import nested::a as y", "E080"),
    ] {
        let e = compile_project("main", source, Target::Check, |_| Ok(lib.into())).unwrap_err();
        assert_eq!(e.code, code, "{source}: {e:?}");
    }
}

#[test]
fn package_library_and_its_siblings_load_once() {
    let mut visited = vec![];
    compile_package(
        "main",
        "import score import score::bits as b fn main(){assert_eq(score::total(),b::points())}",
        Target::Application,
        &["score".into()],
        |p| {
            visited.push(p.to_owned());
            Ok(match p {
                "score::lib" => "import bits pub fn total()->Int{return points()}",
                "score::bits" => "pub fn points()->Int{return 25}",
                _ => panic!("{p}"),
            }
            .into())
        },
    )
    .unwrap();
    assert_eq!(visited, ["score::lib", "score::bits"]);
    let e = compile_project("main", "import nested::a", Target::Check, |p| {
        Ok(if p == "nested::a" {
            "import b"
        } else {
            "import a"
        }
        .into())
    })
    .unwrap_err();
    assert_eq!(e.code, "E081");
}

#[test]
fn namespace_isolation_includes_variants_test_names_and_generics() {
    let package = r#"struct T { x:Int } pub enum Mode { On, Off } test "defaults" {assert(true)}"#;
    let source = r#"
        import a as first
        import b as second
        enum Local { On }
        fn id<T>(x:T)->T{return x}
        test "defaults" {let flag=On assert_eq(flag,Local::On) assert_eq(id(42),42)}
    "#;
    let code = compile_project("main", source, Target::Tests, |_| Ok(package.into())).unwrap();
    assert!(code.contains("a::defaults") && code.contains("b::defaults"));
    let e = compile_project(
        "main",
        "import a as first fn f(){let x=Off}",
        Target::Check,
        |_| Ok(package.into()),
    )
    .unwrap_err();
    assert_eq!(e.code, "E032");
}
