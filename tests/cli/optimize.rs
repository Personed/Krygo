use super::*;

fn built(p: &Project) -> Output {
    let app = format!("optimized{EXE_SUFFIX}");
    p.ok(&["build", "-o", &app]);
    Command::new(p.0.join(app)).output().unwrap()
}

#[test]
fn map_updates_read_the_original_before_insertion() {
    let src = r#"
        fn trace(x:Int)->Int uses Console { print(x) return x }
        fn change<K:Key>(original:Map<K,Int>, k:K)->Map<K,Int> {
            var m=original
            m=put(m,k,m[k].unwrap_or(9)-len(m))
            return m
        }
        fn main() uses Console {
            var m={3:10, 4:50}
            let keep=m
            m=put(m,3,m[3].unwrap_or(trace(100))+trace(m[3].unwrap_or(0)))
            m=put(m,5,m[5].unwrap_or(trace(7))*trace(len(m)))
            m=put(m,6,m[4].unwrap_or(0)/10)
            m=put(m,trace(4),m[trace(3)].unwrap_or(0)%7)
            assert_eq(m,{3:20,4:6,5:14,6:5})
            assert_eq(keep,{3:10,4:50})
            assert_eq(change({"a":1},"b"),{"a":1,"b":8})
            assert_eq(change({true:15},true),{true:14})
            var seen:List<Int>=[]
            for id in m {
                seen=push(seen,id)
                m=remove(m,id)
                m=put(m,99,0)
            }
            assert_eq(seen,[3,4,5,6])
            assert_eq(m,{99:0})
        }
    "#;
    let p = Project::new(src);
    let expected = "100\n10\n7\n2\n4\n3\n";
    assert_eq!(success(built(&p)), expected);
    assert_eq!(p.ok(&["run", "--target", "host"]), expected);
}

#[test]
fn checked_operations_keep_the_original_diagnostic_in_optimized_builds() {
    for (src,line,operator) in [
        ("fn main(){\nvar a={1:9223372036854775807}\na=put(a,1,a[1].unwrap_or(0)+1)\n}",3,'+'),
        ("fn main(){\nvar a={1:42}\na=put(a,1,a[1].unwrap_or(0)/0)\n}",3,'/'),
        ("fn twice(n:Int)->Int {\nif n<=0 { return 1152921504606846976 }\nreturn twice(n-1)+twice(n-1)\n}\nfn main(){let x=twice(6)}",3,'+'),
    ] {
        let column=src.lines().nth(line-1).unwrap().find(operator).unwrap()+1;
        let p=Project::new(src);
        failed(built(&p), &format!("{line}:{column} integer overflow or division by zero"));
    }
}

#[test]
fn borrowed_text_preserves_temporary_lifetimes_and_eager_fallbacks() {
    let p = Project::new(
        r#"
        import std::text
        fn note(s:String)->String uses Console { print(s) return s }
        fn main() uses Console {
            let names=["João","Ada"]
            let parts=split(trim(note("  A🏁B  ")),note("🏁"))
            let line=text::join([note("🚗"),names[0].unwrap_or(note("unused")),parts[1].unwrap_or("")],note("→"))
            assert_eq(line,"🚗→João→B")
            assert_eq(names[1].unwrap_or("unknown"),"Ada")
            let err:Result<String,Int>=Err(42)
            let ok:Result<String,Int>=Ok("yes")
            let backup="backup"
            assert_eq(err.unwrap_or(backup),"backup")
            assert_eq(ok.unwrap_or("no"),"yes")
            assert_eq(text::join([],","),"")
            assert_eq(text::join(parts,"-"),"A-B")
        }
    "#,
    );
    assert_eq!(success(built(&p)), "  A🏁B  \n🏁\n🚗\nunused\n→\n");
}

#[test]
fn recursive_helpers_keep_argument_order_and_base_cases() {
    let p = Project::new(
        r#"
        fn tree(n:Int,x:Int)->Int {
            if n<=0 {return x}
            return tree(n-1,x+1)-tree(n-2,x-1)
        }
        fn main() uses Console {
            for n in -2..15 { print(tree(n,10)) }
        }
    "#,
    );
    let result = success(built(&p));
    assert_eq!(result, p.ok(&["run", "--target", "host"]));
    assert_eq!(result, p.ok(&["run", "--target", "native"]));
}
