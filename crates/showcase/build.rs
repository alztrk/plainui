// Windows-only: reserve a larger main-thread stack for the
// showcase binary.
//
// `Showcase::new` constructs the ~1.15 MiB `Showcase` struct
// in-place on the stack (plus its temporaries), which exceeds
// the default 1 MiB main-thread stack reserve and faults with
// STATUS_STACK_OVERFLOW (0xc00000fd) before any window opens.
// Reserve 16 MiB instead; unused reservation costs only address
// space, committed pages grow on demand.
fn main() {
    let target_os = std::env::var_os("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os == "windows" {
        println!("cargo:rustc-link-arg=/STACK:16777216");
        println!(
            "cargo:warning=plainui-showcase: requesting 16 MiB stack reserve (large Showcase::new frame)"
        );
    }
}
