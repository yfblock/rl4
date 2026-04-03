fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let workspace = std::path::Path::new(&manifest_dir).parent().unwrap();
    let target = std::env::var("TARGET").unwrap_or_default();

    let ld_name = if target.starts_with("riscv64") {
        "linker-riscv64.ld"
    } else if target.starts_with("aarch64") {
        "linker-aarch64.ld"
    } else {
        "linker.ld"
    };

    let linker_script = workspace.join(ld_name);
    println!("cargo:rustc-link-arg=-T{}", linker_script.display());
    println!("cargo:rerun-if-changed={}", linker_script.display());

    let user_bin = workspace.join("target").join("user.bin");
    if !user_bin.exists() {
        let _ = std::fs::create_dir_all(user_bin.parent().unwrap());
        let _ = std::fs::write(&user_bin, &[0xEB, 0xFE]);
    }
    println!("cargo:rustc-env=USER_BIN={}", user_bin.display());
    println!("cargo:rerun-if-changed={}", user_bin.display());
}
