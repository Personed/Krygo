use super::*;
#[test]
fn monorepo_docs_and_clean_preserve_other_files() {
    let p = Project::new("fn main() {}");
    for member in ["cup", "rules"] {
        p.ok(&["new", "--lib", member]);
    }
    p.write("krygo.workspace", "rules\n# libraries\ncup\n");
    assert_eq!(
        p.ok(&["workspace", "list"]).lines().collect::<Vec<_>>(),
        ["cup\tcup", "rules\trules"]
    );
    p.write(
        "rules/lib.kg",
        "/// <script> & points\npub fn score(n: Int)->Int{return n}",
    );
    p.ok(&["workspace", "check", "--incremental", ".krygo/build"]);
    p.ok(&["workspace", "doc", "--package", "rules"]);
    let doc = p.0.join("rules/.krygo/doc/index.html");
    assert!(fs::read_to_string(&doc)
        .unwrap()
        .contains("&lt;script&gt; &amp; points"));
    assert!(!p.0.join("cup/.krygo/doc/index.html").exists());
    p.write("rules/.krygo/build/user.txt", "data");
    p.ok(&["workspace", "clean", "--dry-run"]);
    assert!(doc.exists());
    p.ok(&["workspace", "clean"]);
    assert!(!doc.exists());
    assert!(p.0.join("rules/.krygo/build/user.txt").exists());
    p.write("rules/.krygo/doc/index.html", "user content");
    assert!(!p.run(&["doc", "rules"], "").status.success());
    for invalid in ["cup\ncup\n", "../outside", "rules\nmissing"] {
        p.write("krygo.workspace", invalid);
        assert!(!p.run(&["workspace", "list"], "").status.success());
    }
}
#[test]
fn benchmark_counts_only_measured_samples() {
    let p = Project::new("fn main() uses Console {print(42)}");
    let json = p.ok(&["bench", "--json", "--samples", "3"]);
    let data: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(data["samples_ns"].as_array().unwrap().len(), 3);
    assert!(data["median_ns"].as_u64().unwrap() <= data["p95_ns"].as_u64().unwrap());
    assert!(!p.run(&["bench", "--samples", "0"], "").status.success());
}
#[test]
fn isolated_edits_recheck_only_changed_bodies() {
    let p = Project::new("");
    let run = |source: &str| {
        p.write("main.kg", source);
        let out = Command::new(env!("CARGO_BIN_EXE_krygo"))
            .current_dir(&p.0)
            .env("KRYGO_CHECK_STATS", "1")
            .args(["check", "--incremental", "cache"])
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        String::from_utf8(out.stderr).unwrap()
    };
    let f = "fn a()->Int{return 1}\ntest \"check\"{assert_eq(a(),1)}\nfn b()->Int{return a()}";
    assert!(run(f).contains("checked bodies: 3"));
    assert!(run(&f.replace("return 1", "return 1000")).contains("checked bodies: 1"));
    assert!(run(&f.replace("a(),1", "a(),300")).contains("checked bodies: 2"));
    p.write("main.kg", &f.replace("return 1", "return 1} fn a() {"));
    assert!(!p
        .run(&["check", "--incremental", "cache"], "")
        .status
        .success());
}

#[test]
fn signature_edits_invalidate_importers_and_keep_unrelated_branches() {
    let p = Project::new("import cup import hotel fn main() uses Console{print(cup::total())}");
    p.write(
        "cup.kg",
        "import race pub fn total()->Int{return race::score()}",
    );
    p.write("race.kg", "pub fn score()->Int{return 1}");
    p.write("hotel.kg", "pub fn id()->Int{return 1}");
    p.ok(&["check", "--incremental", "cache"]);
    p.write("race.kg", "pub fn score()->Int uses Console{return 1}");
    let error = p.run(&["check", "--incremental", "cache", "--json"], "");
    assert!(!error.status.success());
    assert!(String::from_utf8_lossy(&error.stdout).contains("E040"));
    p.write(
        "cup.kg",
        "import race pub fn total()->Int uses Console{return race::score()}",
    );
    let output = Command::new(env!("CARGO_BIN_EXE_krygo"))
        .current_dir(&p.0)
        .env("KRYGO_CHECK_STATS", "1")
        .args(["check", "--incremental", "cache"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("checked bodies: 3"),
        "{output:?}"
    );
}

#[cfg(unix)]
#[test]
fn regular_package_paths_never_bypass_links_in_parent_directories() {
    let p = Project::new("import rules fn main(){rules::play()}");
    p.ok(&["init"]);
    p.ok(&["new", "--lib", "rules"]);
    p.write("rules/lib.kg", "pub fn play(){}");
    p.ok(&["add", "rules", "rules"]);
    let args = ["check", "--incremental", "cache"];
    p.ok(&args);
    let other = Project::new("");
    other.write("lib.kg", "pub fn play(){}");
    fs::rename(p.0.join("rules"), p.0.join("saved")).unwrap();
    std::os::unix::fs::symlink(&other.0, p.0.join("rules")).unwrap();
    let r = p.run(&args, "");
    assert!(!r.status.success());
    assert!(String::from_utf8_lossy(&r.stderr).contains("path leaves the project"));
    fs::remove_file(p.0.join("rules")).unwrap();
    std::os::unix::fs::symlink("saved", p.0.join("rules")).unwrap();
    p.ok(&args);
}

#[test]
fn module_workers_report_errors_in_discovery_order() {
    let p = Project::new("import a import b fn main(){}");
    let functions = (0..2050)
        .map(|i| format!("fn f{i}()->Int{{return {i}}}\n"))
        .collect::<String>();
    for module in ["a", "b"] {
        p.write(
            &format!("{module}.kg"),
            &format!("{functions}fn broken()->Int{{return false}}"),
        );
    }
    for _ in 0..3 {
        let error = p.run(&["check", "--json", "--incremental", "cache"], "");
        assert!(!error.status.success());
        assert!(
            String::from_utf8_lossy(&error.stdout).contains("a.kg"),
            "{error:?}"
        );
    }
}

#[test]
fn workspace_json_is_one_ordered_report_even_on_check_failure() {
    let p = Project::new("");
    for member in ["a", "b", "c"] {
        p.ok(&["new", "--lib", member]);
    }
    p.write("krygo.workspace", "c\nb\na\n");
    let json = p.ok(&["workspace", "outdated", "--json"]);
    let reports: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(reports["a"], serde_json::json!([]));
    assert_eq!(reports.as_object().unwrap().len(), 3);
    p.write("b/lib.kg", "fn broken()->Int{return false}");
    let output = p.run(&["workspace", "check", "--json"], "");
    assert!(!output.status.success());
    let reports: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(reports["a"]["ok"], true);
    assert_eq!(reports["b"]["ok"], false);
    assert!(reports.get("c").is_none());
    let single = p.ok(&["workspace", "check", "--package", "a", "--json"]);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&single).unwrap(),
        serde_json::json!({"ok":true})
    );
}

#[test]
fn documentation_keeps_only_each_declarations_header() {
    let p = Project::new("/// One\nfn first() uses Console {print(\"🚀\")} pub fn second(\n n: Int // {\n) -> Int {return n}\nextern \"C\" fn third(); fn fourth(){}");
    p.ok(&["doc"]);
    let page = fs::read_to_string(p.0.join(".krygo/doc/index.html")).unwrap();
    assert!(
        page.contains("<pre>pub fn second( n: Int ) -&gt; Int</pre><p></p>"),
        "{page}"
    );
    assert!(page.contains("<pre>extern &quot;C&quot; fn third()</pre>"));
    assert!(page.contains("<pre>fn fourth()</pre>"));
    assert!(!page.contains("🚀"));
    assert_eq!(page.matches("<p>One</p>").count(), 1);
}

#[test]
fn clean_preserves_similarly_named_unrelated_files() {
    let p = Project::new("fn main(){}");
    p.ok(&["check", "--incremental", ".krygo/build"]);
    let base = p.0.join(".krygo/build");
    let generated = fs::read_dir(&base).unwrap().next().unwrap().unwrap().path();
    let other = base.join("check-personal");
    fs::create_dir(&other).unwrap();
    let saved = other.join("0123456789abcdef.kgc");
    fs::write(&saved, "user data").unwrap();
    p.ok(&["clean"]);
    assert!(saved.is_file());
    assert!(fs::read_dir(generated).unwrap().next().is_none());
}

#[test]
fn report_keeps_raw_samples_and_never_truncates() {
    let p = Project::new("fn main() uses Console {print(17)}");
    let flags = [
        "bench",
        "--target",
        "native",
        "--samples",
        "3",
        "--report",
        "run.json",
        "--json",
    ];
    let a = p.ok(&flags);
    let data: serde_json::Value = serde_json::from_str(&a).unwrap();
    assert!(data["bytes"].as_u64().unwrap() > 0);
    assert!(data["mad_ns"].as_u64().is_some());
    assert_eq!(data["samples_ns"].as_array().unwrap().len(), 3);
    assert!(!p.run(&flags, "").status.success());
    assert_eq!(fs::read_to_string(p.0.join("run.json")).unwrap(), a);
}
