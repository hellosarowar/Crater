// Embeds assets/icon.ico in the setup exe (GNU toolchain uses windres).
use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let icon = PathBuf::from("../assets/icon.ico");
    let rc = PathBuf::from("../assets/crater.rc");
    println!("cargo:rerun-if-changed={}", icon.display());
    println!("cargo:rerun-if-changed={}", rc.display());

    if env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() != "windows" || !rc.exists() {
        return;
    }
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let res_obj = out_dir.join("crater_icon.o");
    for tool in ["windres", "x86_64-w64-mingw32-windres"] {
        let ok = Command::new(tool)
            .args([
                "-I",
                "../assets",
                "-i",
                rc.to_str().unwrap_or("crater.rc"),
                "-o",
                res_obj.to_str().unwrap_or("icon.o"),
                "-O",
                "coff",
            ])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
        if ok {
            println!("cargo:rustc-link-arg-bins={}", res_obj.display());
            return;
        }
    }
    println!("cargo:warning=windres not found; setup exe gets no icon");
}
