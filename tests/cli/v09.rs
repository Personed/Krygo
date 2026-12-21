use super::*;

#[test]
fn incremental_check_validates_transitive_sources_and_unsaved_buffers() {
    let p = Project::new("import cup fn main() uses Console{print(total())}");
    p.write(
        "cup.kg",
        "import points pub fn total()->Int{return score()}",
    );
    let good = "pub fn score()->Int{return 1234}";
    p.write("points.kg", good);
    let check = ["check", "--json", "--incremental", "cache"];
    let expect = |status: &str| {
        let result = p.run(&check, "");
        assert!(
            String::from_utf8_lossy(&result.stderr).contains(status),
            "{result:?}"
        );
        assert_eq!(success(result).trim(), r#"{"ok":true}"#);
    };
    expect("checked");
    expect("reused");
    p.write("points.kg", &good.replace("1234", "true"));
    let err = p.run(&check, "");
    assert!(!err.status.success());
    assert!(String::from_utf8_lossy(&err.stdout).contains("points.kg"));
    let repeated = p.run(&check, "");
    assert!(!repeated.status.success());
    assert_eq!(repeated.stdout, err.stdout);
    assert!(String::from_utf8_lossy(&repeated.stderr).contains("reused diagnostic"));
    fs::remove_file(p.0.join("points.kg")).unwrap();
    assert!(!p.run(&check, "").status.success());
    p.write("points.kg", good);
    expect("reused");
    let input = ["check", "--json", "--incremental", "cache", "--stdin"];
    assert!(!p.run(&input, "fn main(){ print(0) }").status.success());
    let folder = fs::read_dir(p.0.join("cache"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    // A cached diagnostic can coexist with the last successful table.
    for entry in fs::read_dir(folder).unwrap() {
        fs::write(entry.unwrap().path(), "damaged").unwrap();
    }
    expect("checked");
    expect("reused");
}

#[test]
fn check_re_resolves_packages_and_tree_lists_local_dependencies() {
    let p = Project::new("import cup fn main() uses Console{print(cup::total())}");
    p.ok(&["init"]);
    p.ok(&["new", "--lib", "a"]);
    p.ok(&["new", "--lib", "b"]);
    p.write("a/lib.kg", "pub fn total()->Int{return 42}");
    p.write("b/lib.kg", "fn total()->Int{return 42}");
    p.ok(&["add", "cup", "a"]);
    let cmd = ["check", "--incremental", "cache"];
    p.ok(&cmd);
    assert!(p
        .ok(&["tree", "--json"])
        .contains(r#""name":"cup","source":null,"commit":null"#));
    p.ok(&["remove", "cup"]);
    p.ok(&["add", "cup", "b"]);
    failed(p.run(&cmd, ""), "E082");
    failed(p.run(&["tree", "--json", "--json"], ""), "krygo");
}

#[test]
fn symbol_batches_preserve_escaped_names_and_order() {
    let mut source = String::new();
    for n in 0..350 {
        source.push_str(&format!(r#"test "café \"{n}\"\t" {{ assert(true) }} "#));
    }
    let p = Project::new(&source);
    let all: Vec<serde_json::Value> = serde_json::from_str(&p.ok(&["symbols", "--json"])).unwrap();
    assert_eq!(all.len(), 350);
    for (i, row) in all.iter().enumerate() {
        assert_eq!(row["name"], format!("café \"{i}\"\t"));
    }
}

#[test]
fn symbols_include_private_and_exported_names_without_compiler_prefixes() {
    let p = Project::new("import a import b fn main(){ missing() }");
    p.write("a.kg", r#"pub fn score(){} test "a::b" { assert_eq(1,1) }"#);
    p.write("b.kg", "fn score(){}");
    let json = p.ok(&["symbols", "--json"]);
    assert_eq!(json.matches(r#""name":"score""#).count(), 2);
    assert!(json.contains(r#""name":"score","public":true"#));
    assert!(json.contains(r#""name":"score","public":false"#));
    assert!(json.contains(r#""kind":"test","name":"a::b""#));
    assert!(!json.contains("__kg_mod_"));
    let text = success(p.run(
        &["symbols", "--stdin"],
        "pub struct Car { laps: Int } enum Team { Red, Blue }",
    ));
    assert!(text.contains("pub struct Car") && text.contains("enum Team"));
}

#[test]
fn rust_reuses_only_self_updates_and_preserves_eager_arguments() {
    let p = Project::new(
        r#"
        import std::text
        fn trace(x: Int) -> Int uses Console { print(x) return x }
        fn alternate() -> List<Int> uses Console { print(99) return [12] }
        fn main() uses Console {
            var xs = [4, 5]
            let saved = xs
            xs = set(xs, trace(0), trace(xs[1].unwrap_or(8))).unwrap_or(xs)
            assert_eq(xs, [5, 5])
            assert_eq(saved, [4, 5])
            xs = set(xs, trace(-1), trace(9)).unwrap_or(xs)
            xs = set(xs, 9223372036854775807, trace(7)).unwrap_or(xs)
            assert_eq(xs, [5, 5])
            xs = set(xs, 0, 11).unwrap_or(alternate())
            assert_eq(xs, [11, 5])
            xs = set(xs, 8, 10).unwrap_or(saved)
            assert_eq(xs, [4, 5])
            var words = ["one"; 3]
            let old = words
            words = set(words, 2, text::upper(words[0].unwrap_or(""))).unwrap_or(words)
            assert_eq(old[2], Some("one"))
            assert_eq(words[2], Some("ONE"))
            let parts = ["José", "🏁"]
            let joined = text::join(parts, " ")
            assert(text::contains(joined, text::replace(text::lower("JOSÉ"), "j", "J")))
            assert_eq(parts, ["José", "🏁"])
        }
    "#,
    );
    assert_eq!(p.ok(&["run"]), "0\n5\n-1\n9\n7\n99\n");
}

#[test]
fn borrowed_parameters_keep_value_semantics_and_workers_own_inputs() {
    let p = Project::new(
        r#"
        import std::task
        import std::text
        struct Row { items: List<String>, tag: String }
        fn id<T>(v: T) -> T { return v }
        fn keep(row: Row) -> Row { return row }
        fn duplicate(values: List<String>) -> List<String> { return values }
        fn label(values: List<String>) -> String { return text::join(values, ":") }
        fn count(row: Row) -> Int { return len(row.items) }
        fn read(row: Row) -> Result<Int, String> { return Ok(count(row)) }
        fn lookup(rows: Map<Int, Row>, fallback: Row) -> Row {
            return rows[1].unwrap_or(fallback)
        }
        fn main() uses Console {
            var x = Row(items: ["a","b"], tag: "first")
            let db = {1: x}
            let old = keep(x)
            let job = task::spawn(count(x))
            let generic = task::spawn(id(x))
            x = Row(items: ["c"], tag: "second")
            assert_eq(lookup(db, x), old)
            assert_eq(task::join(job), 2)
            assert_eq(task::join(generic), old)
            assert_eq(id(old), keep(old))
            assert_eq(duplicate(old.items), ["a","b"])
            assert_eq(task::map([old, x], count), [2, 1])
            assert_eq(task::batch([x, old], 2, count), [1, 2])
            assert_eq(task::try_map([old, x], 1, read), Ok([2, 1]))
            print(label(keep(old).items))
        }
    "#,
    );
    assert_eq!(p.ok(&["run"]), "a:b\n");
}
