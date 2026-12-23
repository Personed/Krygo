// Opt-in, thread-local inspection. A parallel worker's internal events stay
// within the single parent task.item step used by the trace protocol.
#[derive(Default)]
struct DbgFrame {
    name: &'static str,
    file: usize,
    line: usize,
    vars: Vec<(&'static str, String)>,
}

#[derive(Default)]
struct Debugger {
    frames: Vec<DbgFrame>,
    step: bool,
    protocol: bool,
    stops: Vec<String>,
}
thread_local! {
    static DEBUGGER:RefCell<Debugger>=RefCell::new({
        let stops:Vec<_>=std::env::var("KRYGO_STOPS").unwrap_or_default().split_whitespace().map(str::to_owned).collect();
        Debugger { step: stops.is_empty(), stops, protocol:std::env::var_os("KRYGO_PROTOCOL").is_some(), frames:Vec::new() }
    });
}
struct DbgGuard(Option<usize>);
impl Drop for DbgGuard {
    fn drop(&mut self) {
        DEBUGGER.with(|d| {
            let mut d = d.borrow_mut();
            if let Some(size) = self.0 {
                if let Some(frame) = d.frames.last_mut() {
                    frame.vars.truncate(size)
                }
            } else {
                d.frames.pop();
            }
        })
    }
}
fn dbg_enter(name: &'static str, file: usize, line: usize) -> DbgGuard {
    DEBUGGER.with(|d| {
        d.borrow_mut().frames.push(DbgFrame {
            name,
            file,
            line,
            vars: Vec::new(),
        })
    });
    DbgGuard(None)
}
fn dbg_scope() -> DbgGuard {
    DbgGuard(Some(
        DEBUGGER.with(|d| d.borrow().frames.last().map_or(0, |f| f.vars.len())),
    ))
}
fn dbg_line(file: usize, line: usize) {
    DEBUGGER.with(|d| {
        if let Some(f) = d.borrow_mut().frames.last_mut() {
            f.file = file;
            f.line = line;
        }
    });
}
// A large map must not allocate a second unbounded pretty-printed copy.
fn dbg_var(name: &'static str, value: &impl Debug, new: bool) {
    struct Preview(String);
    impl std::fmt::Write for Preview {
        fn write_str(&mut self, s: &str) -> std::fmt::Result {
            let room = 512 - self.0.len();
            if s.len() <= room {
                self.0.push_str(s);
                return Ok(());
            }
            let mut n = room;
            while !s.is_char_boundary(n) {
                n -= 1
            }
            self.0.push_str(&s[..n]);
            Err(std::fmt::Error)
        }
    }
    DEBUGGER.with(|d| {
        if let Some(f) = d.borrow_mut().frames.last_mut() {
            let mut preview = Preview(String::new());
            if write!(preview, "{value:?}").is_err() {
                preview.0.push('…')
            }
            if !new {
                if let Some((_, old)) = f.vars.iter_mut().rev().find(|(k, _)| *k == name) {
                    *old = preview.0;
                    return;
                }
            }
            f.vars.push((name, preview.0));
        }
    });
}
fn dbg_stop(id: usize, kind: &str, site: Option<(usize, usize)>) {
    DEBUGGER.with(|d|{
        let mut d=d.borrow_mut();
        let file=d.frames.last().map_or(0,|f|f.file);
        let (line,col)=site.unwrap_or((0,0));
        if !d.step && !d.stops.iter().any(|s|s==&id.to_string()||s==&format!("@{file}:{line}")||s==&format!("@{file}:{line}:{col}")) {return}
        if let Some(top)=d.frames.last_mut(){top.line=line;}
        if d.protocol {
            for (i,frame) in d.frames.iter().rev().enumerate() {
                let path=std::env::var(format!("KRYGO_FILE_{}",frame.file)).unwrap_or_default();
                eprintln!("@frame\t{i}\t{}\t{}\t{}\t{}",frame.name,encode(&path),frame.line,if i==0{col}else{1});
                for (name,value) in &frame.vars {eprintln!("@local\t{i}\t{name}\t{}",encode(value));}
            }
            eprintln!("@stop\t{id}\t{kind}");
        } else {
            eprintln!("event {id} {kind} at {file}:{line}:{col} [step, continue, stack, locals, break N, quit]");
        }
        loop {
            let mut command=String::new();
            if io_or_fail(io::stdin().read_line(&mut command))==0 {fail("unexpected end of debug commands")}
            match command.trim() {
                "s"|"step"|""=>{d.step=true;break}
                "c"|"continue"=>{d.step=false;break}
                "q"|"quit"=>Runtime::stop_replay(id-1),
                "stack"=>for (i,f) in d.frames.iter().rev().enumerate(){eprintln!("#{i} {} {}:{}",f.name,f.file,f.line)},
                "clear"=>d.stops.clear(),
                cmd if cmd.starts_with("break ")=>d.stops.push(cmd[6..].trim().to_owned()),
                cmd if cmd=="locals" || cmd.starts_with("locals ")=>{
                    let i=cmd.split_whitespace().nth(1).unwrap_or("0").parse().unwrap_or(usize::MAX);
                    if let Some(f)=d.frames.iter().rev().nth(i){
                        for (name,value) in &f.vars {eprintln!("{name} = {value}")}
                    } else { eprintln!("unknown frame") }
                }
                _=>eprintln!("unknown debug command"),
            }
        }
    })
}
