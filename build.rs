//! Add Explorer resources to the Windows executable.
fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=assets/flipoxide.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/flipoxide.ico")
            .set("ProductName", "Flipoxide")
            .set("FileDescription", "Flipoxide")
            .set("OriginalFilename", "flipoxide.exe")
            .compile()?;
    }
    Ok(())
}
