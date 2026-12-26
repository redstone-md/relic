fn main() {
    // The languages are built in from this folder; a file added to it has
    // to be picked up even when no Rust source changed.
    println!("cargo:rerun-if-changed=locales");

    #[cfg(windows)]
    describe_program();
}

/// Gives the program its icon and name in Explorer and the taskbar.
#[cfg(windows)]
fn describe_program() {
    const ICON: &str = "../../packaging/icons/relic.ico";
    println!("cargo:rerun-if-changed={ICON}");
    winresource::WindowsResource::new()
        .set_icon(ICON)
        .set("ProductName", "Relic")
        .set("FileDescription", "Relic")
        .compile()
        .expect("the resource compiler of the Windows SDK runs");
}
