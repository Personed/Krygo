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
        // Almost all scalars map to themselves. Avoid encoding those
        // twice and still keep every scalar of expanding mappings.
        mapped.clear();
        if upper {
            let mut chars = c.to_uppercase();
            let first = chars.next().unwrap();
            if first == c && chars.clone().next().is_none() {
                continue;
            }
            mapped.push(first);
            mapped.extend(chars);
        } else {
            let mut chars = c.to_lowercase();
            let first = chars.next().unwrap();
            if first == c && chars.clone().next().is_none() {
                continue;
            }
            mapped.push(first);
            mapped.extend(chars);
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
    packed_file(out, &format!("{name}.h"), &code);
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

#[path = "src/embedded.rs"]
mod embedded;

// Track a bounded chain per three-byte prefix, including positions
// inside earlier matches. A short distance saves one byte per copy.
// Every match is non-overlapping so decoding needs a single slice copy.
fn pack(source: &[u8]) -> Vec<u8> {
    let mut slots = vec![usize::MAX; 1 << 15];
    let mut links = vec![usize::MAX; source.len()];
    let mut out = Vec::new();
    let mut start = 0;
    for (i, prefix) in source.windows(3).enumerate() {
        let key = u32::from_le_bytes([prefix[0], prefix[1], prefix[2], 0]);
        let slot = (key.wrapping_mul(0x9e37_79b1) >> 17) as usize;
        links[i] = std::mem::replace(&mut slots[slot], i);
        if i < start {
            continue;
        }
        let mut prev = links[i];
        let (mut best, mut distance) = (0, 0);
        for _ in 0..16 {
            if prev == usize::MAX || i - prev > 65535 {
                break;
            }
            let d = i - prev;
            let limit = d.min(67).min(source.len() - i);
            let mut len = 0;
            while len < limit && source[prev + len] == source[i + len] {
                len += 1;
            }
            if len > best && (len >= 4 || (len == 3 && d <= 1024)) {
                best = len;
                distance = d;
                if best == 67 {
                    break;
                }
            }
            prev = links[prev];
        }
        if best == 0 {
            continue;
        }
        literals(&mut out, &source[start..i]);
        if distance <= 1024 && best <= 18 {
            let packed = (((best - 3) as u16) << 10) | (distance - 1) as u16;
            out.extend_from_slice(&(0x8000 | packed).to_be_bytes());
        } else {
            out.push(192 + (best - 4) as u8);
            out.extend_from_slice(&(distance as u16).to_le_bytes());
        }
        start = i + best;
    }
    literals(&mut out, &source[start..]);
    out
}

fn literals(out: &mut Vec<u8>, source: &[u8]) {
    for chunk in source.chunks(128) {
        out.push((chunk.len() - 1) as u8);
        out.extend_from_slice(chunk);
    }
}

fn packed_file(out: &Path, name: &str, input: &str) {
    let packed = pack(input.as_bytes());
    assert_eq!(embedded::unpack(&packed), input, "{name}");
    fs::write(out.join(format!("{name}.packed")), packed).unwrap();
}

fn embed(out: &Path, path: &Path) {
    let input = fs::read_to_string(path).unwrap();
    packed_file(out, path.file_name().unwrap().to_str().unwrap(), &input);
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
    // The independent Unicode tables dominate build script CPU time.
    // Overlap them with compression without changing any generated bytes.
    std::thread::scope(|scope| {
        scope.spawn(|| table(&out, true));
        scope.spawn(|| table(&out, false));
        embed(&out, Path::new("src/runtime.rs"));
        embed(&out, Path::new("support/tls/Cargo.lock"));
        for (dir, suffix) in [("src/runtime", "rs"), ("src/backend/host", "h")] {
            for entry in fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.extension().is_some_and(|ext| ext == suffix) {
                    embed(&out, &path);
                }
            }
        }
        for file in ["core.js", "language.js", "server.js"] {
            let path = Path::new("editors/vscode").join(file);
            println!("cargo:rerun-if-changed={}", path.display());
            embed(&out, &path);
        }
    });
}
