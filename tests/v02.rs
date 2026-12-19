use krygo::{compile, compile_project, Target};

fn rejects(src: &str, expected: &str) {
    let d = compile(src, Target::Check).expect_err(src);
    assert_eq!(d.code, expected, "{src}\n{d:?}");
}

#[test]
fn fixed_lengths_checked_before_codegen() {
    rejects("fn f(){let xs:Array<Int,2>=[1,2,3]}", "E030");
    rejects("fn f(){let xs:[Int;3]=[true;3]}", "E030");
    rejects("fn f(){let xs=[1; -1]}", "E017");
    rejects("fn f(){let xs=[1; 65537]}", "E017");
    rejects("fn f(){let xs:List<Int>=[1;3]}", "E030");
    rejects("fn f(){let xs:Array<Int>=[1]}", "E011");
    rejects("fn f(){let xs:Array<Int,1>=[1] let y=push(xs,2)}", "E063");
    compile(
        "fn f(){let x:[Int;0]=[] let y:Array<String,2>=[\"a\";2]}",
        Target::Check,
    )
    .unwrap();
}

#[test]
fn homogeneous_lists_and_index_domains() {
    rejects("fn f(){let xs=[]}", "E064");
    rejects("fn f(){let xs=[1, true]}", "E030");
    rejects("fn f(){let x=[1][false]}", "E030");
    rejects("fn f(){let x:Int=[1][0]}", "E030");
    rejects("fn f(){let xs=[assert(true)]}", "E034");
    rejects("fn f(){let x=42[0]}", "E063");
    rejects("fn f(){let xs=[1] let y=set(xs,0,\"bad\")}", "E030");
    rejects("fn f(){for x in false {}}", "E063");
    rejects("fn f(){for x in [1] {x = 1}}", "E035");
    rejects("fn f(){let a=[1] a.push(2)}", "E030");
}

#[test]
fn deterministic_maps_reject_unsupported_or_mixed_keys() {
    rejects("fn f(){let m={}}", "E064");
    rejects("fn f(){let m={2.5:1}}", "E062");
    rejects("fn f(m:Map<List<Int>,Int>){}", "E062");
    rejects("fn f(){let m={1:1,true:2}}", "E030");
    rejects("fn f(){let m={1:1,2:false}}", "E030");
    rejects("fn f(){let m={\"a\":1} let x=m[1]}", "E030");
    rejects(
        "fn f(m:Map<String,Int>){let n=put(m,\"key\",false)}",
        "E030",
    );
    rejects("fn f(m:Map<String,Int>){let n=remove(m,0)}", "E030");
}

#[test]
fn generics_enforce_scope_arity_and_type_consistency() {
    rejects("fn f<T,T>(){}", "E020");
    rejects("struct Phantom<T>{x:Int}", "E060");
    rejects("enum Void<T>{ A }", "E060");
    rejects("fn f<Int>(a:Int){}", "E060");
    rejects("fn f(x:T){}", "E021");
    rejects("fn f(t: List<Int,Int>){}", "E060");
    rejects("fn f(x:Result<Int>){}", "E060");
    rejects("fn f<T>(a:T,b:T){} fn bad(){f(1,false)}", "E030");
    rejects(
        "fn id<T>(x:T)->T{return x} fn f(){let x=id<String>(1)}",
        "E030",
    );
    rejects(
        "fn id<T>(x:T)->T{return x} fn f(){let x=id<Int,Bool>(1)}",
        "E060",
    );
    rejects("fn f<T>(x:T){f([x])}", "E060");
    rejects("fn f<T>(x:T)->T{return x+x}", "E051");
    rejects(
        "struct Duo<T>{a:T,b:T} fn f(){let x=Duo(a:1,b:true)}",
        "E030",
    );
    rejects("struct Wrap<T>{x:T} struct Cycle {y:Wrap<Cycle>}", "E022");
}

#[test]
fn enum_construction_and_pattern_binding() {
    rejects("enum Empty{}", "E016");
    rejects("enum E{A,A}", "E020");
    rejects("enum E{_}", "E061");
    rejects("enum E{A(Int)} fn f(){let x=A(true)}", "E030");
    rejects("enum E{A(Int)} fn f(){let x=A}", "E054");
    rejects("enum E{A(Int)} fn f(e:E){match e { A=>{} }}", "E065");
    rejects(
        "enum E{A(Int,Int)} fn f(e:E){match e { A(x,x)=>{} }}",
        "E020",
    );
    rejects(
        "enum E{A(Int)} fn f(e:E){match e { A(x)=>{} } let y=x}",
        "E032",
    );
    rejects("enum Foo{X} enum Bar{X} fn f(){let value=X}", "E061");
    rejects(
        "enum E{A} enum Other{A} fn f(e:E){match e { Other::A=>{} }}",
        "E065",
    );
}

#[test]
fn coverage_and_return_analysis() {
    let err = compile("enum E{A,B,C} fn f(e:E){match e { A=>{} }}", Target::Check).unwrap_err();
    assert_eq!(err.code, "E067");
    assert!(err.message.contains("B, C"));
    rejects("fn f(x:Bool){match x {true=>{},true=>{}}}", "E066");
    rejects("fn f(x:Bool){match x {_=>{},false=>{}}}", "E066");
    rejects("fn f(x:Bool){match x {true=>{},false=>{},_=>{}}}", "E066");
    rejects("fn f(x:Bool){let y=match x {true=>1,false=>\"a\"}}", "E030");
    rejects(
        "fn f(o:Option<Int>)->Int{match o {Some(n)=>{return n} None=>{}}}",
        "E031",
    );
    rejects("fn f(x:Int){match x {_=>{}}}", "E065");
    rejects("fn f(x:Bool){match x {true=>{print(\"a\")} _=>{}}}", "E040");
    rejects(
        "fn f(x:Bool)->Int{match x {true=>{return 1} false=>{return 0}} return 2}",
        "E033",
    );
}

#[test]
fn propagation_preserves_error_type() {
    rejects("fn f(){let x=None}", "E064");
    rejects("fn f(){let x=Ok(1)}", "E064");
    rejects("fn f(){let x=Some(1)?}", "E069");
    rejects(
        "fn f()->Result<Int,Bool>{let v=parse_int(\"1\")? return Ok(v)}",
        "E069",
    );
    rejects(
        "fn f()->Option<Int>{let v=parse_int(\"1\")? return Some(v)}",
        "E069",
    );
    rejects(
        "fn f()->Result<Int,String>{let v=Some(1)? return Ok(v)}",
        "E069",
    );
    rejects("test \"pure\" {let x=Some(1)?}", "E069");
    rejects("fn f(){let x=unwrap_or(Some(1),false)}", "E030");
}

#[test]
fn project_imports_load_once_and_require_pub() {
    let mut visited = vec![];
    let code = compile_project(
        "main",
        "import a import b fn main(){assert_eq(left(),right())}",
        Target::Application,
        |name| {
            visited.push(name.to_string());
            Ok(match name {
                "a" => "import common pub fn left()->Int{return shared()}",
                "b" => "import common pub fn right()->Int{return shared()}",
                "common" => "pub fn shared()->Int{return 42}",
                _ => unreachable!(),
            }
            .into())
        },
    )
    .unwrap();
    assert_eq!(visited, ["a", "common", "b"]);
    assert_eq!(code.matches("fn function_shared(").count(), 1);
    let bad = |root: &str, dep: &str| {
        compile_project("main", root, Target::Check, |_| Ok(dep.to_owned())).unwrap_err()
    };
    assert_eq!(
        bad("import a fn f(){secret()}", "fn secret(){}").code,
        "E082"
    );
    assert_eq!(
        bad("import a fn f(x:Hidden){}", "struct Hidden{}").code,
        "E082"
    );
    assert_eq!(bad("import a", "import main").code, "E081");
    assert_eq!(bad("import a import a", "").code, "E080");
    assert_eq!(bad("import a", "fn main(){}").code, "E024");
    assert_eq!(bad("import a", "fn f(){let n = true + false}").at.file, 1);
    rejects("import absent", "E080");
    rejects("import \"../other\"", "E012");
}

#[test]
fn every_prefix_of_a_generic_module_is_handled() {
    for src in [
        include_str!("../examples/collections.kg"),
        "fn f(){let m:Map<String,List<Int>>={\"one\":[1]} let a=m[\"one\"]}",
    ] {
        for (i, _) in src.char_indices() {
            let _ = compile(&src[..i], Target::Check);
        }
    }
}

#[test]
fn key_bounds_are_enforced_at_definitions_and_call_sites() {
    rejects("fn f<K,V>(m:Map<K,V>){}", "E062");
    rejects("fn f<K:Key>(k:K){} fn bad(){f(1.2)}", "E062");
    rejects("fn f<K:Key>(k:K){} fn bad(){f<Float>(1.2)}", "E062");
    rejects(
        "struct Store<K:Key>{data:Map<K,String>} fn f(s:Store<Float>){}",
        "E062",
    );
    rejects(
        "struct Store<K:Key>{data:Map<K,String>} fn f<U>(s:Store<U>){}",
        "E062",
    );
    rejects("fn f<K:Other>(){}", "E011");
}
