//! Embeds the app icon into the Windows executable as icon resource 1, which GPUI loads for the window and the
//! tray loads by ordinal. Linux takes the PNG at runtime instead.

const ICON: &str = "../../assets/runharvester-node.ico";

fn main() {
    println!("cargo:rerun-if-changed={ICON}");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();

        resource.set_icon(ICON);
        resource.compile().expect("embed the Windows icon resource");
    }
}
