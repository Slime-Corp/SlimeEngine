//! Links the Jolt that `build-jolt.sh` built: `JOLT_VARIANT` names which, `double` by default.

fn main() {
    println!("cargo:rerun-if-env-changed=JOLT_VARIANT");
    let variant = std::env::var("JOLT_VARIANT").unwrap_or_else(|_| "double".into());
    let root = std::env::var("CARGO_MANIFEST_DIR").expect("cargo names the package's folder");
    let folder = format!("{root}/target/jolt/{variant}");
    println!("cargo:rerun-if-changed={folder}/libjolt_shim.a");
    println!("cargo:rustc-link-search=native={folder}");
    println!("cargo:rustc-link-search=native={folder}/jolt");
    println!("cargo:rustc-link-lib=static=jolt_shim");
    println!("cargo:rustc-link-lib=static=Jolt");
    println!("cargo:rustc-link-lib=dylib=stdc++");
    println!("cargo:rustc-env=JOLT_VARIANT={variant}");
}
