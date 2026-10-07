//! Embeds the Porygon-Z icon into the Windows executable (Explorer, shortcuts, taskbar), and
//! lists the bundled Pokémon pictures for `src/sprites.rs`.

fn main() {
    println!("cargo:rerun-if-changed=assets/porygon-z.ico");
    #[cfg(windows)]
    winresource::WindowsResource::new().set_icon("assets/porygon-z.ico").compile().expect("embedding the app icon");

    // assets/sprites/<national dex number>.webp
    println!("cargo:rerun-if-changed=assets/sprites");
    let dir = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets/sprites");
    let mut sprites: Vec<(u16, std::path::PathBuf)> = std::fs::read_dir(&dir)
        .expect("reading assets/sprites")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter_map(|p| Some((p.file_stem()?.to_str()?.parse().ok()?, p)))
        .collect();
    sprites.sort();
    let mut out = String::from("pub static SPRITES: &[(u16, &[u8])] = &[
");
    for (n, p) in sprites {
        out += &format!("    ({n}, include_bytes!({:?})),
", p.display().to_string());
    }
    out += "];
";
    std::fs::write(std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("sprites.rs"), out).expect("writing sprites.rs");
}
