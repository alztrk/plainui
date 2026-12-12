//! Embeds `plainui.ico` as icon resource ID 1 in the showcase exe.
//!
//! GPUI's Windows platform loads the window icon via
//! `LoadImageW(module, 1, IMAGE_ICON, ...)`; without the resource the
//! class icon is null and the taskbar button renders icon-less.
//! No extra dependency: drives the Windows SDK `rc.exe` directly and
//! links the resulting `.res` into the binary. Best-effort: any
//! failure only warns (the app runs fine without an embedded icon).

use std::path::{Path, PathBuf};
use std::process::Command;

fn find_rc() -> Option<PathBuf> {
    // PATH first (where.exe on Windows runners).
    if let Ok(out) = Command::new("where").arg("rc.exe").output()
        && out.status.success()
        && let Some(first) = String::from_utf8_lossy(&out.stdout)
            .lines()
            .next()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
    {
        return Some(first);
    }
    // Fall back to the newest installed Windows SDK.
    let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut versions: Vec<PathBuf> = std::fs::read_dir(kits)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    versions.sort();
    versions
        .into_iter()
        .rev()
        .map(|v| v.join("x64").join("rc.exe"))
        .find(|p| p.exists())
}

fn main() {
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }
    let Ok(manifest_dir) = std::env::var("CARGO_MANIFEST_DIR").map(PathBuf::from) else {
        return;
    };
    let icon = manifest_dir.join("plainui.ico");
    if !icon.exists() {
        println!("cargo:warning=plainui.ico missing; skipping icon embed");
        return;
    }
    println!("cargo:rerun-if-changed={}", icon.display());
    let Some(rc) = find_rc() else {
        println!("cargo:warning=rc.exe not found; skipping icon embed");
        return;
    };
    let Ok(out_dir) = std::env::var("OUT_DIR").map(PathBuf::from) else {
        return;
    };
    let rc_file = out_dir.join("plainui.rc");
    let res_file = out_dir.join("plainui.res");
    // Resource compiler accepts absolute paths in quotes, but treats
    // backslashes inside them as escapes (`\a` in `D:\a\...`).
    let icon_path = icon.display().to_string().replace('\\', "\\\\");
    if std::fs::write(&rc_file, format!("1 ICON \"{icon_path}\"\n")).is_err() {
        println!("cargo:warning=failed to write rc file; skipping icon embed");
        return;
    }
    let compiled = Command::new(&rc)
        .args([
            "/fo",
            &res_file.to_string_lossy(),
            &rc_file.to_string_lossy(),
        ])
        .status()
        .is_ok_and(|s| s.success());
    if !compiled || !res_file.exists() {
        println!("cargo:warning=rc.exe failed; skipping icon embed");
        return;
    }
    println!("cargo:rustc-link-arg={}", res_file.display());
}
