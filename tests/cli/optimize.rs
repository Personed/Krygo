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
    assert_eq!(p.ok(&["run", "--target", "native"]), expected);
}

#[test]
fn match_returns_preserve_live_inputs_and_repeated_payloads() {
    let p = Project::new(
        r#"
        fn require<T>(item:Option<T>)->Result<T,String> {
            return match item { Some(value)=>Ok(value), None=>Err("missing") }
        }
        fn duplicate<T>(item:Option<T>)->List<T> {
            return match item { Some(value)=>[value,value], None=>[] }
        }
        fn again<T>(item:Option<T>)->Option<T> {
            return match item { Some(value)=>item, None=>None }
        }
        fn present(item:Option<List<String>>)->Bool {
            return match item { Some(_)=>true, None=>false }
        }
        fn key()->String uses Console { print("key") return "ação" }
        fn main() uses Console {
            let table={"ação":["🏁","á"]}
            assert(contains(table,key()))
            let item=table[key()]
            assert(present(item))
            assert_eq(require(item).unwrap_or([]),["🏁","á"])
            assert_eq(again(item),item)
            assert_eq(duplicate(item),[["🏁","á"],["🏁","á"]])
            assert(!require(table["missing"]).is_ok())
        }
    "#,
    );
    assert_eq!(success(built(&p)), "key\nkey\n");
}

#[test]
fn record_and_split_loops_preserve_the_snapshot_when_sources_change() {
    let p = Project::new(
        r#"
        struct Driver { name:String }
        struct Team { drivers:List<Driver> }
        fn copy(team:Team)->List<Driver> {
            var result:List<Driver>=[]
            for driver in team.drivers {
                for other in team.drivers {
                    if driver.name == other.name { result=push(result,other) }
                }
            }
            return result
        }
        fn note(s:String)->String uses Console { print(s) return s }
        fn main() uses Console {
            let original=[Driver(name:"Ana"),Driver(name:"Léo")]
            var team=Team(drivers:original)
            let saved=copy(team)
            var names:List<String>=[]
            for driver in team.drivers {
                match driver.name == "Ana" {
                    true=>{ team=Team(drivers:[]) }
                    false=>{}
                }
                names=push(names,driver.name)
            }
            assert_eq(names,["Ana","Léo"])
            assert_eq(saved,original)
            assert_eq(len(team.drivers),0)
            var input="A🚗🚗B🚗"
            var sep="🚗"
            var fields:List<String>=[]
            for field in split(input,sep) {
                input="changed"
                sep=","
                fields=push(fields,field)
            }
            assert_eq(fields,["A","","B",""])
            for field in split(note("é"),note("")) { print(field) }
        }
    "#,
    );
    assert_eq!(success(built(&p)), "é\n\n\né\n\n");
}

#[test]
fn checked_operations_keep_the_original_diagnostic_in_optimized_builds() {
    let cases = [
        ("fn main(){\nvar a={1:9223372036854775807}\na=put(a,1,a[1].unwrap_or(0)+1)\n}", '+'),
        ("fn main(){\nvar a={1:42}\na=put(a,1,a[1].unwrap_or(0)/0)\n}", '/'),
        ("fn twice(n:Int)->Int {\nif n<=0 { return 1152921504606846976 }\nreturn twice(n-1)+twice(n-1)\n}\nfn main(){let x=twice(6)}", '+'),
        ("fn main(){var n=9223372036854775807\nif false {n=n-1} else {\nif true {n=n+1} else {n=n-2} }}", '+'),
    ];
    for (src, operator) in cases {
        let column = src.lines().nth(2).unwrap().find(operator).unwrap() + 1;
        let p = Project::new(src);
        failed(
            built(&p),
            &format!("3:{column} integer overflow or division by zero"),
        );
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

#[test]
fn conditional_increments_keep_short_circuiting_and_check_only_the_selected_operand() {
    let p = Project::new(
        r#"
        fn probe(x:Int)->Bool uses Console { print(x) return x<1 }
        fn main() uses Console {
            var total = 9223372036854775807
            for i in 0..3 {
                if probe(i) {total=total-2}
                else {if probe(0-i) {total=total+1} else {total=total+99}}
            }
            print(total)
            var a=4
            var b=8
            if probe(0) {a=a+1} else {b=b-1}
            assert_eq(a,5)
            assert_eq(b,8)
        }
    "#,
    );
    assert_eq!(
        success(built(&p)),
        "0\n1\n-1\n2\n-2\n9223372036854775807\n0\n"
    );
}

#[test]
fn last_element_keeps_empty_state_branches_and_snapshots() {
    let p = Project::new(
        r#"
        fn tail(xs:List<Int>)->Int { return xs[len(xs)-1].unwrap_or(17) }
        fn step(n:Int)->Int {
            var xs:List<Int>=[]
            var acc=tail(xs)
            for i in 0..n {
                if i % 2 == 0 {xs=push(xs,tail(xs)+i)}
                acc=acc+xs[len(xs)-1].unwrap_or(33)
            }
            return acc
        }
        fn main() uses Console {
            assert_eq(step(0),17)
            assert_eq(step(4),89)
            var xs:List<Int>=[]
            for i in 0..8193 {xs=push(xs,i*2)}
            let old=xs
            xs=push(xs,tail(xs)+1)
            assert_eq(len(xs),8194)
            assert_eq(tail(old),16384)
            assert_eq(tail(xs),16385)
            for i in 2..0 {xs=push(xs,123)}
            for i in -3..2 {xs=push(xs,i)}
            assert_eq(len(xs),8199)
            assert_eq(xs[8194],Some(0-3))
            print(tail(xs))
        }"#,
    );
    assert_eq!(success(built(&p)), "1\n");
}

#[test]
fn range_append_does_not_preallocate_an_entire_untrusted_range() {
    let p = Project::new(
        "fn main(){\nvar xs:List<Int>=[]\nfor i in 0..9223372036854775807 {xs=push(xs,1/i)}\n}",
    );
    failed(built(&p), "integer overflow or division by zero");
}

#[test]
fn borrowed_access_preserves_snapshots_and_text_ownership() {
    let p = Project::new(
        r#"
        import std::text
        import std::task
        struct Entry { items: List<Int> }
        fn echo(s:String)->String {return s}
        fn parts(s:String, delimiter:String)->List<String> {return split(s,delimiter)}
        fn mark(s:String)->String uses Console {print(s) return s}
        fn main() uses Console {
            var xs=[Entry(items:[12])]
            var fallback=Entry(items:[22])
            let first=xs[0].unwrap_or(fallback)
            let absent=xs[4].unwrap_or(fallback)
            xs=set(xs,0,fallback).unwrap_or(xs)
            fallback=Entry(items:[33])
            assert_eq(first.items,[12])
            assert_eq(absent.items,[22])
            let names=parts("Rio|東京","|")
            let saved=echo(names[1].unwrap_or(mark("eager")))
            assert_eq(saved,"東京")
            assert_eq(echo(parts("ab,c",",")[0].unwrap_or("")),"ab")
            assert_eq(text::upper(names[0-1].unwrap_or("ok")),"OK")
            let job=task::spawn(echo(saved))
            assert_eq(task::join(job),"東京")
            assert_eq(task::map(names,echo),names)
        }"#,
    );
    assert_eq!(success(built(&p)), "eager\n");
}

#[test]
fn fused_list_reductions_keep_the_original_error_order() {
    // A failure in the second update takes precedence over the earlier
    // iteration's failed reduction. With a valid update, report the fold.
    let src = r#"fn main() uses Console {
        var items=[1,9223372036854775807]
        let old=items
        for i in 0..len(items) {
            let next=items[i].unwrap_or(0)+1
            items=set(items,i,next).unwrap_or(items)
        }
        var count=9223372036854775807
        for j in 0..len(items) {
            count=count+old[j].unwrap_or(3)+items[j].unwrap_or(0)
        }
        print(count)
    }"#;
    let f = |source: &str, line: usize| {
        let col = source.lines().nth(line - 1).unwrap().find('+').unwrap() + 1;
        failed(
            built(&Project::new(source)),
            &format!("{line}:{col} integer overflow"),
        );
    };
    f(src, 5);
    f(&src.replace("[1,9223372036854775807]", "[1,2]"), 10);
}

#[test]
fn only_fuse_independent_updates_and_dead_snapshots() {
    let p = Project::new(
        r#"
        fn points(input:List<Int>)->Int {
            var values=input
            let before=values
            for i in 0..len(values) {
                let next=values[i].unwrap_or(0)+i
                values=set(values,i,next*3).unwrap_or(values)
            }
            var total=5
            for j in 0..len(values) {
                total=total-before[j].unwrap_or(7)+values[j].unwrap_or(1)
            }
            return total
        }
        fn main() uses Console {
            print(points([]))
            print(points([2,4,8]))
            var xs=[1,2,3]
            let old=xs
            for i in 0..len(xs) {
                xs=set(xs,i,xs[i-1].unwrap_or(1)+2).unwrap_or(xs)
            }
            var acc=0
            for i in 0..len(xs) {acc=acc+old[i].unwrap_or(1)+xs[i].unwrap_or(1)}
            print(acc)
            print(old[1].unwrap_or(0))
            print(xs[2].unwrap_or(0))
        }
    "#,
    );
    assert_eq!(success(built(&p)), "5\n42\n21\n2\n7\n");
}

#[test]
fn ordered_map_reduction_respects_key_order_and_fallback_effects() {
    let p = Project::new(
        r#"
        fn digits(m:Map<Int,Int>)->Int {
            var n=0
            for k in m { n=n*10+m[k].unwrap_or(99) }
            return n
        }
        fn stamp(k:Int)->Int uses Console { print(k) return 99 }
        fn main() uses Console {
            var m={4:5, 1:3, 2:7}
            assert_eq(digits(m),375)
            assert_eq(digits({}),0)
            var n=0
            for k in m { n=n+m[k].unwrap_or(stamp(k)) }
            assert_eq(n,15)
            for k in m { m=remove(m,k) }
            assert_eq(digits(m),0)
        }
    "#,
    );
    assert_eq!(success(built(&p)), "1\n2\n4\n");
}

#[test]
fn bounded_integer_paths_keep_sign_boundaries_and_final_loop_value() {
    let p = Project::new(
        r#"
        fn scan(n:Int)->Int {
            var d=3
            while d*d<=n && n%d!=0 {d=d+2}
            return d
        }
        fn stride(n:Int)->Int {
            var d=4
            while d*d<=n && n%d!=0 {d=d+6}
            return d
        }
        fn positive(n:Int)->Int {return n%4294967295}
        fn main() uses Console {
            for n in -2..300 {
                print(scan(n))
                print(stride(n))
            }
            print(positive(-9223372036854775808))
            print(positive(4294967295))
            print(positive(4294967296))
            print(positive(9223372036854775807))
            print(-19%7)
            print(19%4294967296)
        }"#,
    );
    let out = success(built(&p));
    assert_eq!(out, p.ok(&["run", "--target", "host"]));
    assert!(out.ends_with("-2147483648\n0\n1\n2147483647\n-5\n19\n"));
}

#[test]
fn failed_checks_in_fused_loops_preserve_the_operator_location() {
    // Reach an overflowing square on the skipped multiple in two steps.
    for (src,op) in [
        ("fn main(){let n=9223372036854775807\nvar d=2\nwhile d*d<=n && n%d!=0 {d=d+2000000000}}",'*'),
        ("fn main(){var m:Map<Int,Int>={}\nfor i in 0..2 {let k=i%1\nm=put(m,k,m[k].unwrap_or(9223372036854775806)+1)}}",'+'),
        ("fn main(){\nlet x=1\nlet y=x%0}",'%'),
        ("fn main(){\nlet x=-9223372036854775808\nlet y=x%(-1)}",'%'),
    ] {
        let column=src.lines().nth(2).unwrap().find(op).unwrap()+1;
        failed(built(&Project::new(src)),&format!("3:{column} integer overflow or division by zero"));
    }
}

#[test]
fn bounded_map_and_record_moves_preserve_snapshots_and_out_of_bounds_fallbacks() {
    let p = Project::new(
        r#"
        struct Entry {items:List<Int>}
        fn row(i:Int)->Entry {return Entry(items:[i,i+1])}
        fn main() uses Console {
            var m:Map<Int,Int>={}
            for i in -22..22 {
                let k=i%7
                let delta=i*3
                m=put(m,k,m[k].unwrap_or(i)-delta)
            }
            for k in m { print(k) print(m[k].unwrap_or(0)) }
            var xs=[row(1),row(2)]
            let old=xs
            var total=0
            for i in -1..4 {
                let item=row(i+10)
                xs=set(xs,i,item).unwrap_or(xs)
                let current=xs[i].unwrap_or(item)
                total=total+current.items[1].unwrap_or(0)+item.items[0].unwrap_or(0)
            }
            assert_eq(old,[row(1),row(2)])
            assert_eq(xs,[row(10),row(11)])
            assert_eq(total,115)
            print(total)
        }"#,
    );
    assert_eq!(success(built(&p)), p.ok(&["run", "--target", "host"]));
}

#[test]
fn borrowed_columns_and_trimmed_joins_keep_empty_fields_and_unicode_edges() {
    let p = Project::new(
        r#"
        import std::text
        fn read(s:String)->String {
            let parts=split(trim(s),"🚗")
            let first=text::upper(parts[0].unwrap_or("absent"))
            let second=parse_int(parts[1].unwrap_or("17")).unwrap_or(21)
            let third=parts[2].unwrap_or("missing")
            return first+str(second)+third
        }
        fn join(a:String,b:String,sep:String)->String {
            let all=text::join([a,b],sep)
            return trim(all)
        }
        fn main() {
            assert_eq(read("  ß🚗13🚗Á🚗tail  "),"SS13Á")
            assert_eq(read("🚗🚗"),"21")
            assert_eq(read(""),"17missing")
            assert_eq(join("　 A "," B　"," → "),"A  →  B")
            assert_eq(join("  ","　"," → "),"→")
            assert_eq(join("","  x ","  "),"x")
            assert_eq(join(" y  ","","  "),"y")
        }"#,
    );
    assert_eq!(success(built(&p)), "");
}

#[test]
fn guarded_loops_match_the_host_for_both_paths_and_preserve_the_last_item() {
    let p = Project::new(
        r#"
        fn limit(n:Int)->Int uses Console {print(n) return n}
        fn simulate(n:Int, seed:Int)->Int uses Console {
            var state=seed
            var total=0
            for i in 0..limit(n) {
                state=(state*17+i)%101
                if state<24 {total=total+1} else {total=total+2}
            }
            return state+total
        }
        fn near_limit(n:Int)->Int {
            var value=4294967290
            var total=0
            for i in 0..n {
                value=(value*1+i)%4294967291
                total=total+value+i
            }
            return total+value
        }
        fn series(n:Int, start:Int)->Int {
            var items:List<Int>=[]
            var total=start
            for j in 0..n {
                items=push(items,3+j*55%13+j*7%7+j*2%11)
                total=total+items[len(items)-1].unwrap_or(2)
            }
            return total+items[len(items)-1].unwrap_or(0)
        }
        fn main() uses Console {
            for n in -1..83 {
                print(simulate(n,100))
                print(simulate(n,-5))
                print(simulate(n,101))
                print(near_limit(n))
                print(series(n,-20))
                print(series(n,9223372036854770000))
            }
        }
    "#,
    );
    assert_eq!(success(built(&p)), p.ok(&["run", "--target", "host"]));
}

#[test]
fn failed_range_proofs_do_not_hide_or_reorder_overflows() {
    let producer = r#"fn make(n:Int)->List<Int> {
        var data:List<Int>=[]
        for i in 0..n {data=push(data,i*9223372036854775807%3)}
        return data
    }
    fn main() uses Console {
        var data=make(3)
        let saved=data
        for i in 0..len(data) {
            let item=data[i].unwrap_or(0)+1/0
            data=set(data,i,item).unwrap_or(data)
        }
        var total=0
        for i in 0..len(data) {total=total+saved[i].unwrap_or(0)+data[i].unwrap_or(0)}
        print(total)
    }"#;
    let recurrence = "fn main(){\nvar x=9223372036854775807\nfor i in 0..4 {x=(x*17+i)%101}}";
    let sum = "fn main(){var l:List<Int>=[]\nvar n=9223372036854775807\nfor i in 0..2 {l=push(l,i+1) n=n+l[len(l)-1].unwrap_or(0)}}";
    for (src, op) in [(producer, "*"), (recurrence, "*"), (sum, "+l")] {
        let col = src.lines().nth(2).unwrap().find(op).unwrap() + 1;
        failed(
            built(&Project::new(src)),
            &format!("3:{col} integer overflow"),
        );
    }
}

#[test]
fn owned_match_payloads_leave_snapshots_and_later_reads_intact() {
    let p = Project::new(
        r#"
        fn main() {
            let saved:Option<List<Int>>=Some([1,2])
            var out:List<Int>=[]
            match saved {
                Some(v) => {out=v assert_eq(out,[1,2])}
                None => {}
            }
            out=push(out,3)
            match saved {
                Some(v) => {
                    assert_eq(v,[1,2])
                    for i in 0..2 {out=v}
                    out=v
                    assert_eq(v,[1,2])
                }
                None => {}
            }
            assert_eq(out,[1,2])
        }
    "#,
    );
    success(built(&p));
}

#[test]
fn returning_constructors_preserves_shared_inputs_and_repeated_reads() {
    let src = r#"
        struct Pair { left:List<Int>, right:List<Int>, name:String }
        fn make(a:List<Int>, title:String)->Option<Pair> {
            let items=push(a,3)
            return Some(Pair(left:items,right:push(items,len(items)),name:title))
        }
        fn by_id(p:Pair)->Result<Map<Int,Pair>,String> {
            let entries:Map<Int,Pair>={}
            let local=p
            return Ok(put(entries,1,local))
        }
        fn main(){
            let blank=Pair(left:[0],right:[0],name:"")
            let pair=make([1,2],"ok").unwrap_or(blank)
            assert_eq(pair.left,[1,2,3])
            assert_eq(pair.right,[1,2,3,3])
            assert_eq(pair.name,"ok")
            assert_eq(by_id(pair),Ok({1:pair}))
        }
    "#;
    let code = krygo::compile(src, krygo::Target::Application).unwrap();
    assert!(code.contains("xs.insert((1i64),v_local)"));
    assert_eq!(success(built(&Project::new(src))), "");
}

#[test]
fn prelude_types_remain_available_without_standard_imports() {
    let p = Project::new(
        r#"
        struct Payload { data:Json, response:HttpResponse }
        fn main(){
            let value=Payload(data:Json::Int(7),response:HttpResponse(status:200,body:"ok"))
            assert_eq(value.data,Json::Int(7))
            assert_eq(value.response.body,"ok")
        }
    "#,
    );
    assert_eq!(success(built(&p)), "");
}

#[test]
fn borrowed_input_survives_nested_calls_escapes_and_replay() {
    let source = r#"
        fn field(line:String)->String {
            let parts=split(line,",")
            let first=parts[0].unwrap_or("missing")
            return first
        }
        fn keep(line:String)->Map<String,String> {
            let key=trim(line)
            let parts=split(key,",")
            let first=parts[0].unwrap_or("")
            let empty:Map<String,String>={}
            return put(empty,key,first)
        }
        fn pair(line:String)->String uses Console {
            let other=field(input())
            return line+"|"+other
        }
        fn main() uses Console {
            print(pair(input()))
            print(field(input()))
            assert_eq(keep("key,rest"),{"key,rest":"key"})
        }
    "#;
    let code = krygo::compile(source, krygo::Target::Application).unwrap();
    assert!(code.contains("rt.with_input("));
    assert!(code.contains("let v_first=fields.next().unwrap_or(\"missing\");"));
    let p = Project::new(source);
    let data = "one\r\nø,2\n🏁,last";
    let expected = "one|ø\n🏁\n";
    assert_eq!(success(p.run(&["run"], data)), expected);
    assert_eq!(
        success(p.run(&["run", "--record", "read.ktr"], data)),
        expected
    );
    assert_eq!(p.ok(&["replay", "main.kg", "read.ktr"]), expected);
    failed(p.run(&["run"], "one\n"), "unexpected end of input");
}

#[test]
fn map_snapshots_keep_old_records_and_preserve_key_order() {
    let src = r#"
        struct Row { name:String, cells:List<Int> }
        fn save(m:Map<Int,Row>, k:Int, row:Row)->Map<Int,Row> {
            return put(m,k,row)
        }
        fn ordered(m:Map<Int,Row>)->List<Row> {
            return values(m)
        }
        fn make(n:Int)->List<Row> {
            var rows:Map<Int,Row>={}
            for i in 0..n {
                let item=Row(name:"row",cells:[i,len(rows)])
                rows=put(rows,n-len(rows),item)
            }
            return values(rows)
        }
        fn main() {
            let a=Row(name:"A",cells:[1])
            let b=Row(name:"B",cells:[2,3])
            let empty:Map<Int,Row>={}
            let one=save(empty,7,a)
            let other=save(one,7,b)
            let both=save(one,3,b)
            let replaced=save(both,3,a)
            assert_eq(len(empty),0)
            assert_eq(ordered(other),[b])
            assert_eq(ordered(replaced),[a,a])
            assert_eq(ordered(both),[b,a])
            assert_eq(ordered(one),[a])
            assert_eq(make(2),[Row(name:"row",cells:[1,1]),Row(name:"row",cells:[0,0])])
            var seen:Map<String,Row>={}
            let kept=Row(name:"x",cells:[4])
            seen=put(seen,kept.name,kept)
            assert_eq(seen[kept.name],Some(kept))
        }
    "#;
    let code = krygo::compile(src, krygo::Target::Application).unwrap();
    assert!(code.contains("map_snapshot(&(v_m)"));
    assert!(code.contains("v_rows.insert(key,v_item)"));
    assert!(code.contains("(v_rows).into_values()"));
    assert!(code.contains("(v_m).values().cloned()"));
    success(built(&Project::new(src)));
}
