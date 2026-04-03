fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let target = std::env::var("TARGET").unwrap_or_default();

    let ld_name = if target.starts_with("aarch64") {
        "linker-aarch64.ld"
    } else {
        "linker.ld"
    };

    let linker_script = std::path::Path::new(&manifest_dir).join(ld_name);
    println!("cargo:rustc-link-arg=-T{}", linker_script.display());
    println!("cargo:rerun-if-changed={}", linker_script.display());
}
