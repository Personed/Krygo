//! Build the Unicode data once with the same Rust toolchain as Krygo.
use sha2::{Digest, Sha256};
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

// Include check inputs in the compiler, so a repeated check does not
// need to read and hash the whole executable on every editor invocation.
fn fingerprint(hash: &mut Sha256, path: &Path) {
    if path.is_dir() {
        let mut children: Vec<_> = fs::read_dir(path)
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        children.sort();
        for file in children {
            if !file.is_symlink() {
                fingerprint(hash, &file);
            }
        }
    } else {
        let bytes = fs::read(path).unwrap();
        hash.update(path.to_string_lossy().as_bytes());
        hash.update([0]);
        hash.update((bytes.len() as u64).to_le_bytes());
        hash.update(bytes);
    }
}

fn main() {
    let mut hash = Sha256::new();
    for path in ["build.rs", "Cargo.toml", "Cargo.lock", "src", "support"] {
        println!("cargo:rerun-if-changed={path}");
        fingerprint(&mut hash, Path::new(path));
    }
    let rustc = std::process::Command::new(env::var_os("RUSTC").unwrap())
        .arg("-vV")
        .output()
        .unwrap();
    assert!(rustc.status.success());
    hash.update(rustc.stdout);
    for key in ["TARGET", "PROFILE", "CARGO_ENCODED_RUSTFLAGS"] {
        hash.update(env::var(key).unwrap_or_default());
        hash.update([0]);
    }
    println!("cargo:rustc-env=KRYGO_CHECK_ID={:x}", hash.finalize());
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    table(&out, true);
    table(&out, false);
}
