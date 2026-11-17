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

    // assets/trainers/<game>/<trainer>.webp: the major trainers' faces, for `src/trainer_art.rs`.
    println!("cargo:rerun-if-changed=assets/trainers");
    let dir = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets/trainers");
    let mut faces: Vec<(String, String, std::path::PathBuf)> = Vec::new();
    for game in std::fs::read_dir(&dir).expect("reading assets/trainers").filter_map(|e| e.ok()).filter(|e| e.path().is_dir()) {
        println!("cargo:rerun-if-changed={}", game.path().display());
        for p in std::fs::read_dir(game.path()).expect("reading a game's trainers").filter_map(|e| e.ok().map(|e| e.path())) {
            if p.extension().is_some_and(|x| x == "webp") {
                faces.push((game.file_name().to_string_lossy().into_owned(), p.file_stem().unwrap().to_string_lossy().into_owned(), p));
            }
        }
    }
    faces.sort();
    let mut out = String::from("pub static FACES: &[(&str, &str, &[u8])] = &[\n");
    for (game, name, p) in faces {
        out += &format!("    ({game:?}, {name:?}, include_bytes!({:?})),\n", p.display().to_string());
    }
    out += "];\n";
    std::fs::write(std::path::Path::new(&std::env::var("OUT_DIR").unwrap()).join("trainer_faces.rs"), out).expect("writing trainer_faces.rs");
}
