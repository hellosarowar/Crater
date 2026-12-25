use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/crater.rc");
    println!("cargo:rerun-if-changed=assets/icon.ico");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let rc_path = PathBuf::from("assets/crater.rc");
    if !rc_path.exists() {
        return;
    }

    if target_env == "gnu" {
        let res_obj = out_dir.join("crater_icon.o");
        if let Some(tool) = find_windres() {
            let status = Command::new(tool)
                .args([
                    "-I",
                    "assets",
                    "-i",
                    rc_path.to_str().unwrap(),
                    "-o",
                    res_obj.to_str().unwrap(),
                    "-O",
                    "coff",
                ])
                .status()
                .expect("failed to run windres");
            if status.success() {
                println!("cargo:rustc-link-arg-bins={}", res_obj.display());
            } else {
                panic!("windres failed with status {status}");
            }
        } else {
            println!("cargo:warning=windres not found; exe icon will not be embedded");
        }
    }
}

fn find_windres() -> Option<&'static str> {
    for cand in ["windres", "x86_64-w64-mingw32-windres"] {
        if Command::new(cand).arg("--version").output().is_ok() {
            return Some(cand);
        }
    }
    None
}
