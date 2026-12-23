use krygo::{compile, compile_binary, format_source, Backend, Target};

fn build(src: &str, backend: Backend) -> Result<Vec<u8>, krygo::Diagnostic> {
    compile_binary(
        "main",
        src,
        Target::Check,
        backend,
        &[],
        |_| unreachable!(),
        &mut (),
    )
    .map(|b| b.bytes)
}

#[test]
fn foreign_boundaries_are_explicit_and_propagate() {
    let foreign = r#"extern "C" fn bonus(score: Int) -> Int uses Foreign"#;
    let unit = format!("{foreign}\nfn main() uses Console, Foreign {{ print(bonus(10)) }}");
    compile(&unit, Target::Check).unwrap();
    let formatted = format_source(&unit).unwrap();
    assert_eq!(format_source(&formatted).unwrap(), formatted);
    assert!(formatted.contains(foreign));
    assert_eq!(
        compile(&unit, Target::Application).unwrap_err().code,
        "E100"
    );
    assert_eq!(
        compile(&unit.replace("Console, Foreign", "Console"), Target::Check)
            .unwrap_err()
            .code,
        "E040"
    );
    for bad in [
        foreign.replace("\"C\"", "\"Unknown\""),
        foreign.replace("uses Foreign", ""),
        foreign.replace("Foreign", "Console"),
        foreign.replace("score: Int", "score: String"),
        foreign.replace("-> Int", "-> Bool"),
        foreign.replace("bonus", "main"),
        foreign.replace("bonus", "bonus<T>"),
        foreign.replace("score: Int", "a:Int,b:Int,c:Int,d:Int,e:Int,f:Int,g:Int"),
    ] {
        assert_eq!(
            compile(&bad, Target::Check).unwrap_err().code,
            "E100",
            "{bad}"
        );
    }
    let test = format!("{foreign} test \"pure\"{{assert_eq(bonus(12),12)}}");
    assert_eq!(compile(&test, Target::Tests).unwrap_err().code, "E040");
    for target in [Backend::Native, Backend::Pe, Backend::MachO, Backend::Wasm] {
        assert_eq!(build(&unit, target).unwrap_err().code, "E100");
    }
    assert!(build(&unit, Backend::Object).is_ok());
}

#[test]
fn direct_formats_and_subset_diagnostics_are_stable() {
    let src = include_str!("../examples/fibonacci.kg");
    for backend in [
        Backend::Wasm,
        Backend::Native,
        Backend::Pe,
        Backend::MachO,
        Backend::Object,
    ] {
        let first = build(src, backend).unwrap();
        assert_eq!(first, build(src, backend).unwrap());
        match backend {
            Backend::Pe => assert_eq!(&first[..2], b"MZ"),
            Backend::MachO => assert_eq!(&first[..4], b"\xcf\xfa\xed\xfe"),
            Backend::Wasm => assert_eq!(&first[..8], b"\0asm\x01\0\0\0"),
            Backend::Native | Backend::Object => {
                assert_eq!(&first[..4], b"\x7fELF");
                assert_eq!(first[16], if backend == Backend::Native { 2 } else { 1 });
                assert_eq!(first[18], 62);
            }
        }
        build("fn main(){var s=\"x\" s=\"y\" assert(s==\"y\")}", backend).unwrap();
        build("fn main() uses Console{print(\"a\"==\"b\")}", backend).unwrap();
        for managed in [
            "fn main(){let v=[1,2,3]}",
            "fn main(){let v=[1.0,2.0,3.0]}",
            "fn main(){let pi=3.14}",
            r#"fn main(){var s="x" s=s+"y"}"#,
        ] {
            if backend == Backend::Object {
                assert_eq!(build(managed, backend).unwrap_err().code, "E101");
            } else {
                build(managed, backend).unwrap();
            }
        }
        for unsupported in [
            "struct Pair<A,B>{a:A,b:B} struct Node<T>{kids:List<Node<Pair<T,T>>>} fn inspect(n:Node<Int>){} fn main(){}",
            "fn main() uses Clock{let n=now_ms()}",
            "fn main() uses Console{print(input())}",
            "fn main() uses Console{print(input()==\"b\")}",
        ] {
            assert_eq!(build(unsupported, backend).unwrap_err().code, "E101");
        }
        let err = build("fn main(){print(1)}", backend).unwrap_err();
        assert_eq!(err.code, "E040");
    }
    assert_eq!(
        build("fn private(){}", Backend::Wasm).unwrap_err().code,
        "E101"
    );
    assert_eq!(
        build("pub fn memory() uses Console{ print(0) }", Backend::Wasm)
            .unwrap_err()
            .code,
        "E101"
    );
}

#[test]
fn library_exports_and_import_diagnostics_use_real_positions() {
    let src = "import lib as x pub fn calc(n:Int)->Int{return x::square(n)}";
    let err = compile_binary(
        "main",
        src,
        Target::Check,
        Backend::Wasm,
        &[],
        |key| {
            assert_eq!(key, "lib");
            Ok("pub fn square(n:Int)->Int{\nlet a=str(3.14)\nreturn n*n}".into())
        },
        &mut (),
    )
    .err()
    .unwrap();
    assert_eq!((err.code, err.at.file, err.at.line), ("E101", 1, 2));
    assert_eq!(
        build("pub fn switch(n:Int)->Int{return n}", Backend::Object)
            .unwrap_err()
            .code,
        "E100"
    );
    let lib = include_str!("../examples/native/cup.kg");
    assert_eq!(build(lib, Backend::Native).unwrap_err().code, "E024");
    let obj = compile_binary(
        "cup",
        lib,
        Target::Check,
        Backend::Object,
        &[],
        |_| unreachable!(),
        &mut (),
    )
    .unwrap();
    assert!(obj
        .header
        .contains("int64_t cup_total(int64_t, int64_t, int64_t);"));
    assert!(!obj.header.contains("points("));
}
