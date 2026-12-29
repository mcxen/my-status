use std::env;

// macOS reads the name and the reason for a permission from here, since a command has no bundle.
fn main() -> Result<(), env::VarError> {
    let folder = env::var("CARGO_MANIFEST_DIR")?;
    println!("cargo:rerun-if-changed=Info.plist");
    println!("cargo:rustc-link-arg-bins=-Wl,-sectcreate,__TEXT,__info_plist,{folder}/Info.plist");
    Ok(())
}
