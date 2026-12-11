//! Windows-only build script: debug builds get a larger
//! main-thread stack.
//!
//! The release binary fits the default 1 MiB reserve after the
//! stack-size root fixes (boxed TextInputState fields and boxed
//! per-component configs in PlainUIConfig — see
//! crates/plainui/src/config/types.rs). Unoptimized debug frames
//! are several times larger, so debug builds only reserve 8 MiB;
//! committed pages still grow on demand.
fn main() {
    let target_os = std::env::var_os("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let profile = std::env::var("PROFILE").unwrap_or_default();
    if target_os == "windows" && profile == "debug" {
        println!("cargo:rustc-link-arg=/STACK:8388608");
        println!(
            "cargo:warning=plainui-showcase: debug build requesting 8 MiB stack reserve (release fits the default)"
        );
    }
}
