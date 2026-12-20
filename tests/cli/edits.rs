use super::*;

fn compare(p: &Project, buffer: Option<&str>, expected: Option<&str>) -> String {
    let mut args = vec!["check", "--json"];
    if buffer.is_some() {
        args.push("--stdin");
    }
    let input = buffer.unwrap_or_default();
    let full = p.run(&args, input);
    args.extend(["--incremental", "cache"]);
    let cached = p.run(&args, input);
    assert_eq!(cached.status.code(), full.status.code(), "{cached:?}");
    assert_eq!(cached.stdout, full.stdout, "{cached:?}");
    if let Some(status) = expected {
        assert!(cached.status.success(), "{cached:?}");
        assert_eq!(
            String::from_utf8_lossy(&cached.stderr).trim(),
            format!("incremental check: {status}")
        );
    } else {
        assert_eq!(cached.status.code(), Some(1), "{cached:?}");
    }
    String::from_utf8(cached.stdout).unwrap()
}

#[test]
fn edited_bodies_keep_diagnostics_and_other_modules_reusable() {
    let main = "import a import b\nfn main() uses Console {print(a::val() + b::val())}";
    let p = Project::new(main);
    let padding = "🏁".repeat(100);
    let a = format!(
        "// {padding}\r\npub fn val()->Int{{// {padding} }}\r\n if true {{return 4}} return 5}}\r\n\
         test \"pontuação\" {{ assert_eq(val(), 4) }}"
    );
    let b = "pub fn val()->Int{return 2}";
    p.write("a.kg", &a);
    p.write("b.kg", b);
    compare(&p, None, Some("checked"));
    compare(&p, None, Some("reused"));
    let edit = main.replace("print(", "print(\"café 🏁 {{}}\") print(");
    compare(&p, Some(&edit), Some("checked 1, reused 2"));
    compare(&p, Some(&edit.replace("b::val()", "b::missing()")), None);
    compare(&p, Some(&edit), Some("reused"));

    p.write("a.kg", &a.replace("return 4", "return 10"));
    p.write("b.kg", &b.replace('2', "200"));
    compare(&p, Some(&edit), Some("checked 2, reused 1"));
    for invalid in [
        a.replace("return 4", "return true"),
        a.replace("return 5", "print(1) return 5"),
        a.replace("return 4", "return ("),
        a.replace("assert_eq(val(), 4)", "unknown()"),
    ] {
        p.write("a.kg", &invalid);
        assert!(compare(&p, Some(&edit), None).contains("a.kg"));
    }
    p.write("a.kg", &a.replace("return 4", "return 10"));
    compare(&p, Some(&edit), Some("reused"));
    p.write("a.kg", &a.replace("val(), 4", "val(), 9"));
    compare(&p, Some(&edit), Some("checked 1, reused 2"));
    compare(&p, None, Some("checked 1, reused 2"));
}

#[test]
fn changed_declarations_and_imports_rediscover_the_graph() {
    let p = Project::new("import a fn total()->Int{return a::val()}");
    let a = "import b pub fn val()->Int{return b::val()}";
    let b = "pub fn val()->Int{return 1}";
    p.write("a.kg", a);
    p.write("b.kg", b);
    compare(&p, None, Some("checked"));
    for changed in [
        "fn val()->Int{return 1}",
        "pub fn val()->Bool{return true}",
        "pub fn val()->Int uses Console{return 1}",
        "pub fn val(n:Int)->Int{return n}",
        "import a pub fn val()->Int{return a::val()}",
    ] {
        p.write("b.kg", changed);
        compare(&p, None, None);
    }
    p.write("b.kg", b);
    compare(&p, None, Some("reused"));
    p.write("b.kg", &format!("{b} pub struct Point {{x: Int}}"));
    compare(&p, None, Some("checked"));
    p.write(
        "a.kg",
        "import extra import c pub fn val()->Int{return c::val()}",
    );
    p.write("extra.kg", "pub fn val()->Int{return 8}");
    p.write("c.kg", "pub fn val()->Int{\n return false\n}");
    assert!(compare(&p, None, None).contains("c.kg"));
    p.write("c.kg", b);
    compare(&p, None, Some("checked"));
    p.write("c.kg", &b.replace('1', "42"));
    compare(&p, None, Some("checked 1, reused 3"));
}

#[cfg(unix)]
#[test]
fn unchanged_bytes_do_not_bypass_import_path_checks() {
    let p = Project::new("import dep fn main(){dep::run()}");
    let text = "pub fn run(){}";
    let other = Project::new(text);
    p.write("dep.kg", text);
    compare(&p, None, Some("checked"));
    let file = p.0.join("dep.kg");
    fs::remove_file(&file).unwrap();
    std::os::unix::fs::symlink(other.0.join("main.kg"), &file).unwrap();
    assert!(compare(&p, None, None).contains("E080"));
}

#[test]
fn simultaneous_edits_cover_row_and_column_crossings_and_resize() {
    let p = Project::new("import scores fn main() uses Console {print(scores::f00())}");
    let source = (0..90)
        .map(|i| format!("pub fn f{i:02}()->Int{{return {i:02}}}\n"))
        .collect::<String>();
    p.write("scores.kg", &source);
    compare(&p, None, Some("checked"));
    let changed = source
        .replace("return 00", "return 11")
        .replace("return 11}", "return 18}");
    p.write("scores.kg", &changed);
    compare(&p, None, Some("checked 1, reused 1"));
    for bad in [
        "return 00",
        "return 01",
        "return 10",
        "return 11",
        "return 89",
    ] {
        let invalid = source.replace(bad, "return no");
        p.write("scores.kg", &invalid);
        assert!(compare(&p, None, None).contains("scores.kg"));
    }
    // Deletions, insertions, UTF-8 and braces in comments can move several boundaries.
    let resized = source
        .replace("return 01", "return 2")
        .replace("return 89", "// } 🏁\n return 1000");
    p.write("scores.kg", &resized);
    compare(&p, None, Some("checked 1, reused 1"));
    p.write("scores.kg", &source);
    compare(&p, None, Some("checked 1, reused 1"));
    p.write("scores.kg", &source.replace("return 50", "return false"));
    compare(&p, None, None);
    p.write("scores.kg", &source);
    compare(&p, None, Some("reused"));
}

#[test]
fn incremental_name_filter_keeps_ambiguity_aliases_private_names_and_effects() {
    let root = "import a import b import c as alias fn main() uses Console {print(a::f(1))}";
    let p = Project::new(root);
    p.write("a.kg", "pub fn f(n:Int)->Int{return n}");
    p.write(
        "b.kg",
        "pub fn f(n:Int)->Int{return n+2}\nfn hidden()->Int{return 1}",
    );
    p.write("c.kg", "pub fn next(n:Int)->Int{return n+1}");
    compare(&p, None, Some("checked"));
    let alias = root.replace("a::f(1)", "alias::next(10)");
    compare(&p, Some(&alias), Some("checked 1, reused 3"));
    for expr in [
        "f(0)",
        "b::hidden()",
        "next(2)",
        "alias::next(false)",
        "alias::missing(1)",
    ] {
        compare(&p, Some(&root.replace("a::f(1)", expr)), None);
    }
    compare(&p, Some(&alias), Some("reused"));
    p.write("a.kg", "pub fn f(n:Int)->Int{print(n) return n}");
    assert!(compare(&p, Some(&alias), None).contains("E040"));
}

#[test]
fn shared_layouts_keep_distinct_bodies_across_files_and_groups() {
    let p = Project::new("import a import b import c fn main(){}");
    let module = |n: usize, digit: usize| {
        (0..n)
            .map(|i| format!("pub fn f{i:03}()->Int{{return {digit}}}\n"))
            .collect::<String>()
    };
    let a = module(256, 1);
    let b = module(256, 2);
    let c = module(27, 3);
    p.write("a.kg", &a);
    p.write("b.kg", &b);
    p.write("c.kg", &c);
    compare(&p, None, Some("checked"));

    // Same slot, swapped contents, followed by a length change in one file.
    p.write("a.kg", &a.replacen("return 1", "return 2", 1));
    p.write("b.kg", &b.replacen("return 2", "return 1", 1));
    compare(&p, None, Some("checked 2, reused 2"));
    p.write(
        "a.kg",
        &a.replace("f255()->Int{return 1", "f255()->Int{return 10000"),
    );
    compare(&p, None, Some("checked 1, reused 3"));

    // Mix an invalid edit with valid edits in both groups and check recovery.
    p.write(
        "b.kg",
        &b.replace("f049()->Int{return 2", "f049()->Int{return true"),
    );
    p.write(
        "c.kg",
        &c.replace("f026()->Int{return 3", "f026()->Int{return 0"),
    );
    compare(&p, None, None);
    p.write("b.kg", &b);
    compare(&p, None, Some("checked 2, reused 2"));
    compare(&p, None, Some("reused"));
}
