#[path = "./build_common.rs"]
mod common;

use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() {
    // Set the compilation target configuration
    let mut cfgs = common::CfgSet::new();
    common::set_target_cfgs(&mut cfgs);

    println!("cargo:rerun-if-changed=build.rs");

    // Firmware fingerprint: storage written by a different firmware is erased
    // on boot. It is derived from file contents only (no time, no absolute
    // paths), so rebuilding the same sources gives the same UF2 and re-flashing
    // the same UF2 keeps Vial settings and Bluetooth bonds.
    let fingerprint = firmware_fingerprint();
    let out_dir = env::var("OUT_DIR").unwrap();
    fs::write(
        Path::new(&out_dir).join("constants.rs"),
        format!("pub(crate) const FIRMWARE_FINGERPRINT: u32 = {fingerprint:#010x};\n"),
    )
    .expect("Failed to write constants.rs");
}

/// FNV-1a over (relative path, contents) of every source and config file that
/// goes into the firmware image.
fn firmware_fingerprint() -> u32 {
    let rmk_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    // vendor/rmk: rmk, rmk-config, rmk-macro, rmk-types
    let vendor_dir = rmk_dir.parent().unwrap().to_path_buf();

    // (base used for the relative path, file or directory to include)
    let mut roots: Vec<(PathBuf, PathBuf)> = ["rmk", "rmk-config", "rmk-macro", "rmk-types"]
        .iter()
        .map(|name| (vendor_dir.clone(), vendor_dir.join(name)))
        .collect();

    // The keyboard crate is the directory holding the active keyboard.toml.
    println!("cargo:rerun-if-env-changed=KEYBOARD_TOML_PATH");
    if let Some(toml) = env::var_os("KEYBOARD_TOML_PATH").map(PathBuf::from)
        && let Some(app_dir) = toml.parent()
    {
        roots.push((app_dir.to_path_buf(), toml.clone()));
        for name in ["src", "vial.json", "build.rs", "memory.x", "Cargo.toml", "Cargo.lock"] {
            roots.push((app_dir.to_path_buf(), app_dir.join(name)));
        }
    }

    let mut files: Vec<(String, PathBuf)> = Vec::new();
    for (base, root) in &roots {
        if root.exists() {
            println!("cargo:rerun-if-changed={}", root.display());
            collect_files(base, root, &mut files);
        }
    }
    files.sort();
    files.dedup();

    let mut hash: u32 = 0x811c_9dc5;
    let mut feed = |bytes: &[u8]| {
        for b in bytes {
            hash ^= *b as u32;
            hash = hash.wrapping_mul(0x0100_0193);
        }
    };
    for (rel, file) in &files {
        feed(rel.as_bytes());
        feed(&[0]);
        if let Ok(bytes) = fs::read(file) {
            // Ignore CR so CRLF and LF checkouts give the same fingerprint.
            let text: Vec<u8> = bytes.into_iter().filter(|b| *b != b'\r').collect();
            feed(&text);
        }
        feed(&[0]);
    }
    hash
}

fn collect_files(base: &Path, path: &Path, out: &mut Vec<(String, PathBuf)>) {
    if path.is_file() {
        let rel = path.strip_prefix(base).unwrap_or(path);
        out.push((rel.to_string_lossy().replace('\\', "/"), path.to_path_buf()));
        return;
    }
    let Ok(entries) = fs::read_dir(path) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name == "target" || name.starts_with('.') {
            continue;
        }
        collect_files(base, &entry.path(), out);
    }
}
