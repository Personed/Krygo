//! Optional disk snapshot for a check server with an explicit trusted cache.
//! Only compiler-produced, independently checksummed bytes are accepted.
//! The resolver rebuilds the symbol table before attempting any body reuse.
//! Keep enum tags explicit. A new compiler build has its own cache namespace.
use super::{directory, hash, number, read_number, record, take, Record};
use crate::{ir::*, Pos};

pub(super) fn key(root: &str, packages: &[String]) -> Vec<u8> {
    let mut buf = b"typed-v1".to_vec();
    buf.extend_from_slice(&super::aliases(packages));
    buf.extend_from_slice(root.as_bytes());
    buf
}

pub(super) fn save(meta: &Record, packages: &[String], program: &Program) -> Option<Vec<u8>> {
    let graph = record(&meta.files, &meta.groups, packages);
    let mut buf = Vec::with_capacity(graph.len());
    number(&mut buf, graph.len());
    buf.extend_from_slice(&graph);
    program.functions.put(&mut buf);
    if buf.len() > 63 * 1024 * 1024 {
        return None;
    }
    buf.extend_from_slice(&hash(&buf));
    Some(buf)
}

pub(super) fn load<'a>(
    root: &str,
    packages: &[String],
    bytes: &'a [u8],
) -> Option<(Record<'a>, Program)> {
    let (mut input, sum) = bytes.split_at(bytes.len().checked_sub(32)?);
    if hash(input) != sum {
        return None;
    }
    let size = read_number(&mut input)?;
    let meta = directory(root, packages, take(&mut input, size)?)?;
    let functions = Vec::<Function>::get(&mut input, 0)?;
    input.is_empty().then_some((
        meta,
        Program {
            types: vec![],
            functions,
            tests: vec![],
        },
    ))
}

trait Wire: Sized {
    fn put(&self, b: &mut Vec<u8>);
    fn get(i: &mut &[u8], depth: usize) -> Option<Self>;
}
impl Wire for usize {
    fn put(&self, b: &mut Vec<u8>) {
        number(b, *self)
    }
    fn get(i: &mut &[u8], _: usize) -> Option<Self> {
        read_number(i)
    }
}
impl Wire for bool {
    fn put(&self, b: &mut Vec<u8>) {
        b.push(*self as u8)
    }
    fn get(i: &mut &[u8], _: usize) -> Option<Self> {
        match take(i, 1)?[0] {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }
}
impl Wire for String {
    fn put(&self, b: &mut Vec<u8>) {
        number(b, self.len());
        b.extend_from_slice(self.as_bytes())
    }
    fn get(i: &mut &[u8], _: usize) -> Option<Self> {
        let n = read_number(i)?;
        Some(std::str::from_utf8(take(i, n)?).ok()?.to_owned())
    }
}
// Never leak heap strings or allow an unknown symbol name into generated code.
impl Wire for &'static str {
    fn put(&self, b: &mut Vec<u8>) {
        number(b, self.len());
        b.extend_from_slice(self.as_bytes())
    }
    fn get(i: &mut &[u8], d: usize) -> Option<Self> {
        let name = String::get(i, d)?;
        for s in [
            "Once",
            "Persistent",
            "Stream",
            "Parallel",
            "now_ms",
            "task_join",
            "task_cancel",
            "sync_join_all",
            "sync_cancel_all",
            "sync_cancel_and_join",
            "testing_cases",
        ] {
            if s == name {
                return Some(s);
            }
        }
        let f = crate::stdlib::function(&name.replacen('_', "::", 1))?;
        (f.symbol == name).then_some(f.symbol)
    }
}
impl<T: Wire> Wire for Vec<T> {
    fn put(&self, b: &mut Vec<u8>) {
        number(b, self.len());
        for v in self {
            v.put(b)
        }
    }
    fn get(i: &mut &[u8], d: usize) -> Option<Self> {
        let n = read_number(i)?;
        if n > i.len() {
            return None;
        }
        let mut values = Vec::with_capacity(n.min(64));
        for _ in 0..n {
            values.push(T::get(i, d)?)
        }
        Some(values)
    }
}
impl<T: Wire> Wire for Box<T> {
    fn put(&self, b: &mut Vec<u8>) {
        (**self).put(b)
    }
    fn get(i: &mut &[u8], d: usize) -> Option<Self> {
        Some(Box::new(T::get(i, d)?))
    }
}
impl<T: Wire> Wire for Option<T> {
    fn put(&self, b: &mut Vec<u8>) {
        self.is_some().put(b);
        if let Some(t) = self {
            t.put(b)
        }
    }
    fn get(i: &mut &[u8], d: usize) -> Option<Self> {
        Some(if bool::get(i, d)? {
            Some(T::get(i, d)?)
        } else {
            None
        })
    }
}
impl<A: Wire, B: Wire> Wire for (A, B) {
    fn put(&self, b: &mut Vec<u8>) {
        self.0.put(b);
        self.1.put(b)
    }
    fn get(i: &mut &[u8], d: usize) -> Option<Self> {
        Some((A::get(i, d)?, B::get(i, d)?))
    }
}
macro_rules! scalar {
    ($ty:ty) => {
        impl Wire for $ty {
            fn put(&self, b: &mut Vec<u8>) {
                b.extend_from_slice(&self.to_le_bytes())
            }
            fn get(i: &mut &[u8], _: usize) -> Option<Self> {
                Some(Self::from_le_bytes(take(i, 8)?.try_into().ok()?))
            }
        }
    };
}
scalar!(i64);
scalar!(f64);

macro_rules! fields {
    ($ty:ty,$($field:ident),+) => {impl Wire for $ty {
        fn put(&self,b:&mut Vec<u8>){$(self.$field.put(b);)+}
        fn get(i:&mut &[u8],d:usize)->Option<Self>{Some(Self{$($field:Wire::get(i,d)?),+})}
    }};
}
fields!(Function, at, exported, foreign, sig, body);
fields!(Signature, name, generics, params, result, effects);
fields!(Generic, name, key);
fields!(Pos, file, line, column);
fields!(Expr, at, ty, kind);
fields!(Arm, pattern, body);

macro_rules! variants {
    ($ty:ty, $($tag:literal => $v:ident $(($($field:ident),+))?),+) => {
        impl Wire for $ty {
            fn put(&self,buf:&mut Vec<u8>){
                match self {$(Self::$v $(($($field),+))?=>{buf.push($tag);$($($field.put(buf);)+)?}),+}
            }
            fn get(input:&mut &[u8],depth:usize)->Option<Self>{
                if depth>96 {return None}
                Some(match take(input,1)?[0]{
                    $($tag=>Self::$v $(($(variants!(@read $field,input,depth)),+))?),+,
                    _=>return None
                })
            }
        }
    };
    (@read $field:ident,$i:ident,$d:ident)=>{Wire::get($i,$d+1)?};
}
variants!(Effect,0=>Console,1=>Clock,2=>Env,3=>FileRead,4=>FileWrite,5=>Network,6=>Listen,7=>Foreign);
variants!(Ty,0=>Int,1=>Float,2=>Bool,3=>Text,4=>Unit,5=>Param(a),6=>List(a),7=>Array(a,n),8=>Map(a,b),9=>Named(n,args));
variants!(Stmt,0=>Let(n,m,e),1=>Set(n,e),2=>Return(e),3=>If(e,a,b),4=>While(e,a),5=>For(n,a,b,s),6=>Eval(e));
variants!(BatchMode,0=>All,1=>TryMap,2=>Until,3=>Timeout(e));
variants!(Kind,0=>Int(a),1=>Float(a),2=>Bool(a),3=>Text(a),4=>Var(n),5=>Field(e,n),6=>Join(es),
    7=>Call(n,t,es),8=>Spawn(n,t,es),9=>ParallelMap(e,n),10=>Batch(a,b,n,m),11=>Serve(a,b,n,s,m),
    12=>Record(r),13=>Variant(n,es),14=>Op(op,es),15=>Unary(n,e),16=>Binary(a,n,b),17=>Items(es),
    18=>Repeat(e,n),19=>Map(es),20=>Match(e,arms),21=>Try(e));
variants!(Op,0=>Standard(n),1=>Print,2=>Input,3=>Clock,4=>Len,5=>Str,6=>Assert,7=>AssertEq,
    8=>Get,9=>Set,10=>Push,11=>Put,12=>Remove,13=>Contains,14=>Keys,15=>Values,16=>UnwrapOr,
    17=>IsSome,18=>IsOk,19=>ParseInt,20=>Trim,21=>Split);
variants!(Pattern,0=>Wildcard,1=>Bool(a),2=>Variant(n,ns));
variants!(ArmBody,0=>Value(e),1=>Block(s,r));
