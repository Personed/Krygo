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
