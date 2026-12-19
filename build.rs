//! Build the Unicode data once with the same Rust toolchain as Krygo.
use std::env;
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};

// A run maps evenly spaced input scalars to consecutive fixed-width UTF-8
// slices. A slice can contain several scalars (e.g. uppercase ß is SS).
struct Run {
    first: u32,
    last: u32,
    step: u32,
    offset: usize,
    width: usize,
}

fn table(out: &Path, upper: bool) {
    let mut runs = Vec::<Run>::new();
    let mut bytes = Vec::new();
    let mut mapped = String::new();
    for c in '\u{80}'..=char::MAX {
        mapped.clear();
        if upper {
            mapped.extend(c.to_uppercase());
        } else {
            mapped.extend(c.to_lowercase());
        }
        if mapped.as_bytes() == c.encode_utf8(&mut [0; 4]).as_bytes() {
            continue;
        }
        let key = c as u32;
        let offset = bytes.len();
        let width = mapped.len();
        bytes.extend_from_slice(mapped.as_bytes());
        if let Some(run) = runs.last_mut() {
            let step = key - run.last;
            if width == run.width && step <= 2 && (run.first == run.last || step == run.step) {
                run.step = step;
                run.last = key;
                continue;
            }
        }
        runs.push(Run {
            first: key,
            last: key,
            step: 1,
            offset,
            width,
        });
    }

    let name = if upper { "upper" } else { "lower" };
    // The C layout uses a 16-bit byte offset and an 8-bit mapping width.
    assert!(bytes.len() <= u16::MAX as usize);
    let mut code = format!("static const Case {name}[] = {{\n");
    for Run {
        first,
        last,
        step,
        offset,
        width,
    } in runs
    {
        assert!(width <= u8::MAX as usize);
        writeln!(code, "{{{first},{last},{offset},{step},{width}}},").unwrap();
    }
    code.push_str("};\n");
    fs::write(out.join(format!("{name}.h")), code).unwrap();
    // Keep the bytes compact in the compiler. The emitter escapes only the
    // directions requested by the application.
    fs::write(out.join(format!("{name}.bin")), bytes).unwrap();
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    table(&out, true);
    table(&out, false);
}
