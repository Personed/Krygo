use krygo::{
    check_incremental, compile_binary, compile_project, Backend, CheckUpdate, CompilerSession,
    Target,
};
use serde_json::Value;
use std::io::Write;
use std::process::{Command, Stdio};

fn checked(update: CheckUpdate, expected: usize) -> Vec<u8> {
    let CheckUpdate::Checked { record, bodies, .. } = update else {
        panic!("expected a fresh check");
    };
    assert_eq!(bodies, expected);
    record
}

#[test]
fn signature_invalidates_direct_callers_including_aliases_and_tests() {
    let root = "import left as a import right as b
fn one()->Int uses Clock{return a::score()}
fn two()->Int{return b::score()}
test \"right\"{assert_eq(b::score(),2)}
fn three()->Int uses Clock{return one()}";
    let left = "pub fn score()->Int{return 1}\nfn other()->Int{return 3}";
    let right = "pub fn score()->Int{return 2}";
    let run = |src: &str, prior| {
        check_incremental(
            "main",
            root,
            &[],
            |_, n| Ok(if n == "left" { src } else { right }.into()),
            prior,
        )
    };
    let first = checked(run(left, None).unwrap(), 7);
    let changed = left.replace("Int{return 1}", "Int uses Clock{return 1}");
    let second = checked(run(&changed, Some(&first)).unwrap(), 2);
    let broken = changed.replace("uses Clock", "uses Network");
    let full = compile_project("main", root, Target::Check, |n| {
        Ok(if n == "left" { &broken } else { right }.into())
    })
    .unwrap_err();
    assert_eq!(run(&broken, Some(&second)).err().unwrap(), full);
    assert_eq!(full.code, "E040");

    let root = "import left as worker test \"pure\"{assert_eq(worker::score(),1)}";
    let prev = checked(
        check_incremental("main", root, &[], |_, _| Ok(left.into()), None).unwrap(),
        3,
    );
    let error = check_incremental("main", root, &[], |_, _| Ok(changed.clone()), Some(&prev))
        .err()
        .unwrap();
    assert_eq!((error.at.file, error.code), (0, "E040"));
}

#[test]
fn repeated_signatures_keep_edits_and_caller_diagnostics() {
    let root = "import rules fn call()->Int{return rules::score47(1)}";
    let rules: String = (0..48)
        .map(|i| format!("pub fn score{i}(n:Int)->Int{{return n}}\n"))
        .collect();
    let check =
        |text: &str, prior| check_incremental("main", root, &[], |_, _| Ok(text.into()), prior);
    let record = checked(check(&rules, None).unwrap(), 49);
    let signature = "score47(n:Int)->Int";
    for new in [
        "score47(x:Int)->Int",
        "score47(n:String)->String",
        "score47(n:Int)->Int uses Clock",
    ] {
        let changed = rules.replace(signature, new);
        let expected = compile_project("main", root, Target::Check, |_| Ok(changed.clone()))
            .err()
            .unwrap();
        assert_eq!(check(&changed, Some(&record)).err().unwrap(), expected);
    }
    let changed = rules.replace(
        "score47(n:Int)->Int{return n}",
        "score47(n:Int)->Int{return 2}",
    );
    let next = checked(check(&changed, Some(&record)).unwrap(), 1);
    checked(check(&rules, Some(&next)).unwrap(), 1);

    // K8 stored every header in full, so its group digests cannot be reused.
    let mut old = record.clone();
    old[..2].copy_from_slice(b"K8");
    checked(check(&rules, Some(&old)).unwrap(), 49);
}

#[test]
fn callback_effect_edits_reach_nested_uses() {
    let root = "import std::task import work as w
fn mapped()->List<Int>{if true {return task::map([1,2],w::step)} return [0]}";
    let src = "pub fn step(x:Int)->Int{return x+1}";
    let old = checked(
        check_incremental("main", root, &[], |_, _| Ok(src.into()), None).unwrap(),
        2,
    );
    let changed = src.replace("Int{return", "Int uses Clock{return");
    let full = compile_project("main", root, Target::Check, |_| Ok(changed.clone())).unwrap_err();
    let cached = check_incremental("main", root, &[], |_, _| Ok(changed.clone()), Some(&old))
        .err()
        .unwrap();
    assert_eq!(cached, full);
    assert_eq!(cached.code, "E090");
}

#[test]
fn session_reuses_typed_functions_and_emits_the_same_wasm_as_a_clean_build() {
    let root = "import lib pub fn total()->Int{return lib::value()}";
    let lib = "pub fn value()->Int{return item()}\nfn item()->Int{return 1}";
    let mut session = CompilerSession::default();
    let mut previous = Vec::new();
    for (source, count) in [
        (lib.to_owned(), 3),
        (lib.to_owned(), 0),
        (lib.replace("return 1", "return 115"), 1),
        (
            lib.replace("item()}", "item()+1}")
                .replace("return 1", "return 115"),
            1,
        ),
        (lib.replace("return 1", "return 42"), 2),
    ] {
        let mut reads = 0;
        let result = session
            .check("main", root, &[], |name| {
                reads += 1;
                assert_eq!(name, "lib");
                Ok(source.clone())
            })
            .unwrap();
        assert_eq!(reads, 1);
        assert_eq!(result.bodies, count);
        assert_eq!(result.reused, count == 0);
        let emitted = result.binary(Backend::Wasm, &mut ()).unwrap().bytes;
        let clean = compile_binary(
            "main",
            root,
            Target::Check,
            Backend::Wasm,
            &[],
            |_| Ok(source.clone()),
            &mut (),
        )
        .unwrap();
        assert_eq!(emitted, clean.bytes);
        assert_eq!(emitted == previous, count == 0);
        previous = emitted;
    }
}

#[test]
fn session_does_not_retain_failed_edits_or_stale_resolutions() {
    let mut session = CompilerSession::default();
    let root = "import lib fn f()->Int{return lib::value()}";
    let lib = "pub fn value()->Int{return 1}";
    session
        .check("main", root, &[], |_| Ok(lib.into()))
        .unwrap();
    for broken in [
        lib.replace("1", "true"),
        lib.replace("1", "1} fn f(){no()"),
        lib.replace("1", "1//}"),
    ] {
        let full =
            compile_project("main", root, Target::Check, |_| Ok(broken.clone())).unwrap_err();
        let cached = session
            .check("main", root, &[], |_| Ok(broken.clone()))
            .err()
            .unwrap();
        assert_eq!(cached, full);
    }
    let miss = session
        .check("main", root, &[], |_| Err("gone".into()))
        .err()
        .unwrap();
    assert_eq!(miss.code, "E080");
    assert!(
        session
            .check("main", root, &[], |_| Ok(lib.into()))
            .unwrap()
            .reused
    );
    let result = session
        .check("main", root, &["lib".into()], |key| {
            assert_eq!(key, "lib::lib");
            Ok(lib.into())
        })
        .unwrap();
    assert!(!result.reused);
    assert_eq!(result.bodies, 2);
}

#[test]
fn concurrent_parsers_keep_depth_first_diagnostics() {
    let filler = "// 🏁\n".repeat(8500);
    let module = |name: &str| match name {
        "outer" => Ok("import first".into()),
        "first" => Ok(format!("{filler}fn fail(){{ % }}")),
        "second" => Ok(format!("{filler}@")),
        _ => Err("missing".into()),
    };
    for root in [
        "import outer import second",
        "import outer import missing",
        "import missing import outer",
    ] {
        let full = compile_project("main", root, Target::Check, module).unwrap_err();
        let cached = check_incremental("main", root, &[], |_, key| module(key), None)
            .err()
            .unwrap();
        assert_eq!(cached, full);
    }
}

fn server(input: &[u8]) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_krygo"))
        .args(["check-server", "examples/hello.kg"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn stdio_handles_byte_counts_diagnostics_recovery_and_eof() {
    let good = "// início 🏁\npub fn answer()->Int{return 42}";
    let bad = good.replace("42", "false");
    let input = format!(
        "check {}\r\n{good}check {}\n{bad}wasm {}\n{good}check\ncheck\n",
        good.len(),
        bad.len(),
        good.len()
    );
    let response = server(input.as_bytes());
    assert!(response.status.success(), "{response:?}");
    let rows: Vec<Value> = String::from_utf8(response.stdout)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    assert_eq!(rows.len(), 5);
    assert_eq!(rows[0]["bodies"], 1);
    assert_eq!(rows[1]["code"], "E030");
    assert_eq!(rows[1]["line"], 2);
    assert_eq!(rows[2]["reused"], true);
    assert!(rows[2]["wasm"].as_str().unwrap().starts_with("0061736d"));
    assert_eq!(rows[3]["reused"], false);
    assert_eq!(rows[4]["reused"], true);
    for malformed in [
        "check 67108865\n",
        "check 20\nshort",
        "check -1\n",
        "check",
        "run\n",
    ] {
        assert!(!server(malformed.as_bytes()).status.success());
    }
}

#[test]
fn large_leaf_digests_still_detect_content_and_respect_import_changes() {
    let root = "import left import right fn answer()->Int{return left::score()+right::score()}";
    let leaf = format!(
        "// {}\npub fn score()->Int{{return 1}}",
        "a".repeat(512 * 1024)
    );
    let first = checked(
        check_incremental("main", root, &[], |_, _| Ok(leaf.clone()), None).unwrap(),
        3,
    );
    let updated = leaf.replace("return 1", "return 2");
    let run = |other: &str, prior| {
        check_incremental(
            "main",
            root,
            &[],
            |_, name| {
                Ok(if name == "left" {
                    updated.clone()
                } else {
                    other.to_owned()
                })
            },
            prior,
        )
    };
    let second = checked(run(&leaf, Some(&first)).unwrap(), 1);
    let error = run(&leaf.replace("return 1", "return false"), Some(&second))
        .err()
        .unwrap();
    assert_eq!((error.at.file, error.code), (2, "E030"));

    let removed = "fn answer()->Int{return 0}";
    let result = check_incremental(
        "main",
        removed,
        &[],
        |_, _| panic!("removed import"),
        Some(&second),
    )
    .unwrap();
    checked(result, 1);
}

#[test]
fn cache_keys_include_package_aliases_even_for_library_clients() {
    let root = "import lib fn f()->Int{return lib::value()}";
    let sibling = "pub fn value()->Int{return 1}";
    let before = ["unrelated".to_owned()];
    let after = ["lib".to_owned()];
    let old = checked(
        check_incremental("main", root, &before, |_, _| Ok(sibling.into()), None).unwrap(),
        2,
    );
    assert!(krygo::check_package_unchanged(
        "main",
        root,
        &before,
        &old,
        |_, _| Ok(sibling.into())
    ));
    assert!(!krygo::check_unchanged("main", root, &old, |_, _| Ok(
        sibling.into()
    )));
    assert!(!krygo::check_package_unchanged(
        "main",
        root,
        &after,
        &old,
        |_, _| Ok(sibling.into())
    ));
    let error = check_incremental(
        "main",
        root,
        &after,
        |_, key| {
            assert_eq!(key, "lib::lib");
            Ok("pub fn value()->Bool{return true}".into())
        },
        Some(&old),
    )
    .err()
    .unwrap();
    assert_eq!(error.code, "E030");
}
