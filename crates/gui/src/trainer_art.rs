//! The major trainers' faces (gym leaders, Elite Four, champions, rivals, team bosses), as the
//! unified frontend's split icons show them: small square crops with the face in the middle, so a
//! round bubble over the whole picture keeps the face centred (issue #51). Other trainers have none.

use sim::game::GameKind;
use std::collections::HashMap;
use std::sync::Mutex;

// `FACES: &[(&str, &str, &[u8])]`: (game folder, trainer, WebP bytes), from `assets/trainers`.
include!(concat!(env!("OUT_DIR"), "/trainer_faces.rs"));

/// The folder of `assets/trainers` with a game's faces.
fn folder(game: GameKind) -> &'static str {
    match game {
        GameKind::Red | GameKind::Blue | GameKind::Yellow => "gen1",
        GameKind::Crystal => "crystal",
        GameKind::Emerald => "emerald",
        GameKind::FireRed => "frlg",
        GameKind::Platinum => "platinum",
        GameKind::HeartGold | GameKind::SoulSilver => "hgss",
    }
}

/// "LT.SURGE" -> "ltsurge", "TATE&LIZA" -> "tateandliza", "Galactic Boss Cyrus" -> "galacticbosscyrus".
fn key(s: &str) -> String {
    s.replace('&', " and ").chars().filter(|c| c.is_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect()
}

/// The picture for a rival or champion, who go by their class (the player names the rival).
fn by_class(game: GameKind, class: u16, class_name: &str) -> Option<&'static str> {
    let c = class_name.to_uppercase();
    Some(match folder(game) {
        "gen1" if c == "RIVAL1" => "Rival 1",
        "gen1" if c == "RIVAL2" => "Rival 3",
        "gen1" if c == "RIVAL3" => "Champion",
        "crystal" if c == "RIVAL" => {
            if class == 9 { "Rival 1" } else { "Rival 5" }
        }
        "frlg" if c == "RIVAL" => {
            if class <= 81 { "Rival 1" } else { "Rival 6" }
        }
        "platinum" if class == 63 => "Rival",
        "hgss" if c == "RIVAL" => "Rival 1",
        _ => return None,
    })
}

/// The face's (game folder, trainer) for this trainer, if it is a major one with a picture.
pub fn face_of(game: GameKind, class: u16, class_name: &str, name: &str) -> Option<(&'static str, &'static str)> {
    let dir = folder(game);
    let find = |stem: &str| FACES.iter().find(|(g, n, _)| *g == dir && *n == stem).map(|(g, n, _)| (*g, *n));
    if let Some(stem) = by_class(game, class, class_name) {
        return find(stem);
    }
    // Only the trainers the app counts as major (as a replay's battle list does), so a Youngster
    // who happens to share a leader's name gets no picture.
    let label = if key(class_name) == key(name) { class_name.to_string() } else { format!("{class_name} {name}") };
    sim::from_replay::Major::of(&label, "")?;
    let n = key(name);
    if n.len() >= 3 {
        // "MAXIE" -> "Maxie 1", "Cyrus" -> "Galactic Boss Cyrus", Generation 1's "LT.SURGE" -> "Surge".
        let hit = FACES.iter().filter(|(g, _, _)| *g == dir).find(|(_, s, _)| {
            let s = key(s);
            s == n || s.starts_with(&n) || s.ends_with(&n) || (s.len() >= 4 && n.ends_with(&s))
        });
        if let Some((g, s, _)) = hit {
            return Some((g, s));
        }
    }
    if class_name.to_uppercase().starts_with("CHAMPION") {
        return find("Champion");
    }
    None
}

type Textures = std::sync::Arc<Mutex<HashMap<(&'static str, &'static str), Option<egui::TextureHandle>>>>;

fn texture(ctx: &egui::Context, face: (&'static str, &'static str)) -> Option<egui::TextureHandle> {
    let cache: Textures = ctx.data_mut(|d| d.get_temp_mut_or_default::<Textures>(egui::Id::new("trainer-faces")).clone());
    cache
        .lock()
        .unwrap()
        .entry(face)
        .or_insert_with(|| {
            let bytes = FACES.iter().find(|(g, n, _)| (*g, *n) == face)?.2;
            let img = image::load_from_memory_with_format(bytes, image::ImageFormat::WebP).ok()?.to_rgba8();
            let size = [img.width() as usize, img.height() as usize];
            let color = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
            // Pixel art: kept sharp when scaled up.
            Some(ctx.load_texture(format!("trainer-{}-{}", face.0, face.1), color, egui::TextureOptions::NEAREST))
        })
        .clone()
}

/// The trainer's face in a round bubble `size` across, or nothing (no room taken) for a trainer
/// without a picture.
pub fn bubble(ui: &mut egui::Ui, game: GameKind, class: u16, class_name: &str, name: &str, size: f32) -> Option<egui::Response> {
    let tex = face_of(game, class, class_name, name).and_then(|f| texture(ui.ctx(), f))?;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let p = ui.painter();
    let (c, r) = (rect.center(), size / 2.0);
    p.circle_filled(c, r, crate::theme::RAISED);
    // The picture as a disc: a fan of triangles whose texture coordinates follow the circle, so
    // the square crop's middle (the face) is the bubble's middle.
    let inner = r - 1.5;
    let mut mesh = egui::Mesh::with_texture(tex.id());
    mesh.vertices.push(egui::epaint::Vertex { pos: c, uv: egui::pos2(0.5, 0.5), color: egui::Color32::WHITE });
    const STEPS: u32 = 48;
    for i in 0..=STEPS {
        let a = i as f32 / STEPS as f32 * std::f32::consts::TAU;
        let (s, co) = a.sin_cos();
        mesh.vertices.push(egui::epaint::Vertex { pos: c + egui::vec2(co, s) * inner, uv: egui::pos2(0.5 + co * 0.5, 0.5 + s * 0.5), color: egui::Color32::WHITE });
        if i > 0 {
            mesh.add_triangle(0, i, i + 1);
        }
    }
    p.add(egui::Shape::mesh(mesh));
    p.circle_stroke(c, r - 0.75, egui::Stroke::new(1.5, crate::theme::BORDER2));
    Some(resp)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn major_trainers_get_their_face() {
        let f = |g, class, cn: &str, n: &str| face_of(g, class, cn, n).map(|x| x.1);
        assert_eq!(f(GameKind::Red, 34, "BROCK", "BROCK"), Some("Brock"));
        assert_eq!(f(GameKind::Yellow, 36, "LT.SURGE", "LT.SURGE"), Some("Surge"));
        assert_eq!(f(GameKind::Red, 25, "RIVAL1", "BLUE"), Some("Rival 1"));
        assert_eq!(f(GameKind::Red, 43, "RIVAL3", "GARY"), Some("Champion"));
        assert_eq!(f(GameKind::Crystal, 7, "LEADER", "LT.SURGE"), Some("Lt. Surge"));
        assert_eq!(f(GameKind::Crystal, 63, "PKMN TRAINER", "RED"), Some("Red"));
        assert_eq!(f(GameKind::Crystal, 16, "CHAMPION", "LANCE"), Some("Lance"));
        assert_eq!(f(GameKind::Crystal, 42, "RIVAL", "SILVER"), Some("Rival 5"));
        assert_eq!(f(GameKind::Emerald, 32, "LEADER", "ROXANNE"), Some("Roxanne"));
        assert_eq!(f(GameKind::Emerald, 32, "LEADER", "TATE&LIZA"), Some("Tate and Liza"));
        assert_eq!(f(GameKind::Emerald, 53, "MAGMA LEADER", "MAXIE"), Some("Maxie 1"));
        assert_eq!(f(GameKind::Emerald, 50, "PKMN TRAINER", "MAY"), Some("May"));
        assert_eq!(f(GameKind::FireRed, 90, "CHAMPION", "TERRY"), Some("Champion"));
        assert_eq!(f(GameKind::Platinum, 86, "Galactic Boss", "Cyrus"), Some("Galactic Boss Cyrus"));
        assert_eq!(f(GameKind::Platinum, 63, "PKMN Trainer", "Cedric"), Some("Rival"));
        assert_eq!(f(GameKind::HeartGold, 23, "Rival", "Silver"), Some("Rival 1"));
    }

    #[test]
    fn other_trainers_get_none() {
        assert_eq!(face_of(GameKind::Crystal, 4, "YOUNGSTER", "JOEY"), None);
        assert_eq!(face_of(GameKind::Emerald, 5, "COOLTRAINER", "BROCK"), None);
        assert_eq!(face_of(GameKind::Platinum, 90, "PKMN Trainer", "Lucas"), None, "a major with no picture");
    }

    #[test]
    fn every_face_decodes() {
        for (g, n, bytes) in FACES {
            assert!(image::load_from_memory_with_format(bytes, image::ImageFormat::WebP).is_ok(), "{g}/{n}");
        }
    }
}
