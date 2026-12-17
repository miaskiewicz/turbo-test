/// Embedded helpers outside the runner source tree.
const EMBEDDED_OUTSIDE_SRC: &str = "scripts/vue-transform.cjs";
const EMBEDDED_SVGR: &str = "scripts/svgr-transform.cjs";
const EMBEDDED_TINYBENCH: &str = "vendor/tinybench-6.2.3/index.js";

/// A fingerprint of everything that shapes the runner's transforms and runtime (the sources, the
/// embedded runtime among them, and the locked dependency versions): every cache, the default and
/// a TURBO_CACHE_DIR one, is per build (turbo-test#207).
fn build_id() -> String {
    use std::hash::{Hash, Hasher};
    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else {
            return;
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                walk(&p, out);
            } else {
                out.push(p);
            }
        }
    }
    let mut files = Vec::new();
    walk(std::path::Path::new("src"), &mut files);
    walk(std::path::Path::new("vendor"), &mut files);
    walk(std::path::Path::new("vendor/plugin-mocks"), &mut files);
    files.push("Cargo.lock".into());
    files.push("build.rs".into());
    // embedded by src/vue.rs (include_str!), so its content is part of what the build runs
    files.push(EMBEDDED_OUTSIDE_SRC.into());
    files.push(EMBEDDED_SVGR.into());
    files.push(EMBEDDED_TINYBENCH.into());
    files.sort();
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for f in &files {
        f.hash(&mut h);
        std::fs::read(f).unwrap_or_default().hash(&mut h);
    }
    format!("{:016x}", h.finish())
}

fn main() {
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=vendor");
    println!("cargo:rerun-if-changed=vendor/plugin-mocks");
    println!("cargo:rerun-if-changed=Cargo.lock");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={EMBEDDED_OUTSIDE_SRC}");
    println!("cargo:rerun-if-changed={EMBEDDED_SVGR}");
    println!("cargo:rerun-if-changed={EMBEDDED_TINYBENCH}");
    println!("cargo:rustc-env=TT_BUILD_ID={}", build_id());
    // Export the binary's dynamic symbols so dlopen'd native (.node) addons can resolve
    // their undefined `napi_*` imports against our Node-API host implementations.
    //
    // The flag spelling is linker-specific and is NOT interchangeable:
    //   - macOS ld64:    -export_dynamic   (single dash, underscore)
    //   - GNU ld / lld:  --export-dynamic  (double dash, hyphens)
    //
    // Passing the macOS spelling to GNU ld is silently misparsed as `-e xport_dynamic`
    // (`-e` sets the entry symbol). `xport_dynamic` is undefined, so the linker emits a
    // binary with e_entry = 0 — which segfaults inside ld.so at startup, before main()
    // ever runs. (This shipped broken in the linux-x64 prebuilt through v0.2.3.)
    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    match target_os.as_str() {
        "macos" | "ios" => {
            println!("cargo:rustc-link-arg-bins=-Wl,-export_dynamic");
        }
        "windows" => {
            // MSVC link.exe has no equivalent flag; Node-API symbol resolution on
            // Windows works differently, so emit nothing here.
        }
        _ => {
            // Linux and other GNU-ld / lld-linked unixes.
            println!("cargo:rustc-link-arg-bins=-Wl,--export-dynamic");
        }
    }
}
