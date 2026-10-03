//! Embeds the Porygon-Z icon into the Windows executable (Explorer, shortcuts, taskbar).

fn main() {
    println!("cargo:rerun-if-changed=assets/porygon-z.ico");
    #[cfg(windows)]
    winresource::WindowsResource::new().set_icon("assets/porygon-z.ico").compile().expect("embedding the app icon");
}
