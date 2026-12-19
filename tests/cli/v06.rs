use super::*;

#[test]
fn incremental_reuses_functions_relinks_and_recovers_from_damage() {
    for target in ["elf", "pe", "macho", "object", "wasm"] {
        let p = Project::new("import scores fn main() uses Console {print(scores::total(8))}");
        p.write("scores.kg", "pub fn total(n:Int)->Int{return n+1}");
        let build = |dest: &str, hits: usize, misses: usize| {
            let r = p.run(
                &[
                    "build",
                    "--target",
                    target,
                    "--incremental",
                    "cache",
                    "-o",
                    dest,
                ],
                "",
            );
            let stats = String::from_utf8_lossy(&r.stderr);
            assert!(
                stats.contains(&format!("{hits} reused, {misses} compiled")),
                "{stats}"
            );
            success(r);
            fs::read(p.0.join(dest)).unwrap()
        };
        let a = build("first", 0, 2);
        assert_eq!(a, build("second", 2, 0));
        p.write("scores.kg", "pub fn total(n:Int)->Int{return n*5-1}");
        let changed = build("third", 1, 1);
        assert_ne!(a, changed);
        p.ok(&["build", "--target", target, "-o", "clean"]);
        assert_eq!(changed, fs::read(p.0.join("clean")).unwrap());
        let dir = fs::read_dir(p.0.join("cache"))
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        for entry in fs::read_dir(dir).unwrap() {
            fs::write(entry.unwrap().path(), b"truncated").unwrap();
        }
        assert_eq!(changed, build("restored", 0, 2));
        p.write(
            "scores.kg",
            "pub fn total(n:Int)->Int uses Clock{return now_ms()}",
        );
        failed(
            p.run(
                &[
                    "build",
                    "--target",
                    target,
                    "--incremental",
                    "cache",
                    "-o",
                    "invalid",
                ],
                "",
            ),
            "E040",
        );
        assert!(!p.0.join("invalid").exists());
    }
}

#[test]
fn changed_inline_helper_invalidates_cached_loop_but_not_its_caller() {
    for target in ["elf", "pe", "macho", "wasm", "object"] {
        let p = Project::new("");
        let build = |op: &str, file: &str, expected: &str| {
            p.write(
                "main.kg",
                &format!(
                    "fn step(x:Int)->Int{{return x{op}2}}
            fn repeat(n:Int)->Int{{var x=1 for i in 0..n {{x=step(x)}} return x}}
            fn main() uses Console {{print(repeat(6))}}"
                ),
            );
            let r = p.run(
                &[
                    "build",
                    "--target",
                    target,
                    "--incremental",
                    "cache",
                    "-o",
                    file,
                ],
                "",
            );
            let stats = String::from_utf8_lossy(&r.stderr);
            assert!(stats.contains(expected), "{target}: {stats}");
            success(r);
        };
        build("+", "old", "0 reused, 3 compiled");
        build("*", "new", "1 reused, 2 compiled");
        p.ok(&["build", "--target", target, "-o", "clean"]);
        let read = |name: &str| fs::read(p.0.join(name)).unwrap();
        assert_ne!(read("old"), read("new"));
        assert_eq!(read("new"), read("clean"));
    }
}

#[test]
fn direct_compilation_needs_no_toolchain_and_protects_existing_paths() {
    let p = Project::new(include_str!("../../examples/hello.kg"));
    for (target, name) in [
        ("wasm", "main.wasm"),
        ("elf", "main.elf"),
        ("pe", "main.exe"),
        ("macho", "main.macho"),
        ("object", "main.o"),
    ] {
        success(
            Command::new(env!("CARGO_BIN_EXE_krygo"))
                .args(["build", "--target", target])
                .current_dir(&p.0)
                .env("PATH", "")
                .env("RUSTC", "no-rustc")
                .env("CC", "no-cc")
                .output()
                .unwrap(),
        );
        let before = fs::read(p.0.join(name)).unwrap();
        assert!(!p.run(&["build", "--target", target], "").status.success());
        assert_eq!(fs::read(p.0.join(name)).unwrap(), before);
    }
    p.write("keep.h", "original");
    failed(
        p.run(
            &[
                "build", "--target", "object", "--header", "keep.h", "-o", "fresh.o",
            ],
            "",
        ),
        "separate header",
    );
    assert_eq!(fs::read_to_string(p.0.join("keep.h")).unwrap(), "original");
    assert!(!p.0.join("fresh.o").exists());
    for args in [
        vec!["build", "--target", "unknown"],
        vec!["build", "--target", "native", "--tls"],
        vec!["build", "--target", "wasm", "--link", "x.a"],
        vec!["run", "--target", "wasm", "--record", "x.ktr"],
        vec!["run", "--target", "object"],
        vec!["build", "--target", "wasm", "--header", "keep.h"],
        vec!["build", "--tls", "--incremental", "cache"],
    ] {
        assert!(!p.run(&args, "").status.success(), "{args:?}");
    }
}

#[test]
fn rust_incremental_checks_source_changes() {
    let p = Project::new("fn main() uses Console{print(42)}");
    assert_eq!(p.ok(&["run", "--incremental", "cache"]), "42\n");
    p.write("main.kg", "fn main() uses Console{print(57)}");
    assert_eq!(p.ok(&["run", "--incremental", "cache"]), "57\n");
}

#[cfg(any(
    all(
        any(target_os = "linux", target_os = "windows"),
        target_arch = "x86_64"
    ),
    all(target_os = "macos", target_arch = "aarch64")
))]
#[test]
fn native_traps_checked_integer_errors_without_a_signal() {
    for expr in [
        "9223372036854775807+1",
        "-9223372036854775808-1",
        "-(-9223372036854775808)",
        "9223372036854775807*2",
        "4/0",
        "7%0",
        "-9223372036854775808 / -1",
        "-9223372036854775808 % -1",
    ] {
        let p = Project::new(&format!("fn main() uses Console{{print({expr})}}"));
        let result = p.run(&["run", "--target", "native"], "");
        assert_eq!(result.status.code(), Some(1), "{expr}");
        failed(result, "integer overflow or division by zero");
    }
    // Reassignment invalidates the positive-counter proof, even when only
    // one path writes the dangerous divisor. Chosen additions stay checked.
    for body in [
        "var d=1 d=d+2 if n>0 { d=0 } return 9%d",
        "var d=1 d=d+2 if n>0 { d=-1 } return -9223372036854775808/d",
        "var d=1 d=d+n return 5/(d-2)",
        "var d=9223372036854775807 if n>0 { d=d+1 } else { d=d-1 } return d",
        "var d=9223372036854775807 while d>n { d=d+2 } return 1%d",
    ] {
        let p = Project::new(&format!(
            "fn checked(n:Int)->Int{{{body}}} fn main() uses Console{{print(checked(1))}}"
        ));
        let result = p.run(&["run", "--target", "native"], "");
        assert_eq!(result.status.code(), Some(1), "{body}");
        failed(result, "integer overflow or division by zero");
    }
    let p = Project::new("test \"fail\"{assert(false)}");
    failed(
        p.run(&["test", "--target", "native"], ""),
        "assertion failed",
    );
}
