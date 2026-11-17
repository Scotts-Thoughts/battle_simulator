//! Pictures of the Pokémon (Pokémon HOME renders, as Solodex shows them), bundled for
//! national dex numbers 1 to 493 and found by species name, so every game's names work.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

// `SPRITES: &[(u16, &[u8])]`: (national dex number, WebP bytes), from `assets/sprites`.
include!(concat!(env!("OUT_DIR"), "/sprites.rs"));

/// Species in national dex order, as [`key`] writes them.
const NAMES: [&str; 493] = [
    "bulbasaur", "ivysaur", "venusaur", "charmander", "charmeleon", "charizard", "squirtle", "wartortle", "blastoise", "caterpie",
    "metapod", "butterfree", "weedle", "kakuna", "beedrill", "pidgey", "pidgeotto", "pidgeot", "rattata", "raticate",
    "spearow", "fearow", "ekans", "arbok", "pikachu", "raichu", "sandshrew", "sandslash", "nidoranf", "nidorina",
    "nidoqueen", "nidoranm", "nidorino", "nidoking", "clefairy", "clefable", "vulpix", "ninetales", "jigglypuff", "wigglytuff",
    "zubat", "golbat", "oddish", "gloom", "vileplume", "paras", "parasect", "venonat", "venomoth", "diglett",
    "dugtrio", "meowth", "persian", "psyduck", "golduck", "mankey", "primeape", "growlithe", "arcanine", "poliwag",
    "poliwhirl", "poliwrath", "abra", "kadabra", "alakazam", "machop", "machoke", "machamp", "bellsprout", "weepinbell",
    "victreebel", "tentacool", "tentacruel", "geodude", "graveler", "golem", "ponyta", "rapidash", "slowpoke", "slowbro",
    "magnemite", "magneton", "farfetchd", "doduo", "dodrio", "seel", "dewgong", "grimer", "muk", "shellder",
    "cloyster", "gastly", "haunter", "gengar", "onix", "drowzee", "hypno", "krabby", "kingler", "voltorb",
    "electrode", "exeggcute", "exeggutor", "cubone", "marowak", "hitmonlee", "hitmonchan", "lickitung", "koffing", "weezing",
    "rhyhorn", "rhydon", "chansey", "tangela", "kangaskhan", "horsea", "seadra", "goldeen", "seaking", "staryu",
    "starmie", "mrmime", "scyther", "jynx", "electabuzz", "magmar", "pinsir", "tauros", "magikarp", "gyarados",
    "lapras", "ditto", "eevee", "vaporeon", "jolteon", "flareon", "porygon", "omanyte", "omastar", "kabuto",
    "kabutops", "aerodactyl", "snorlax", "articuno", "zapdos", "moltres", "dratini", "dragonair", "dragonite", "mewtwo",
    "mew", "chikorita", "bayleef", "meganium", "cyndaquil", "quilava", "typhlosion", "totodile", "croconaw", "feraligatr",
    "sentret", "furret", "hoothoot", "noctowl", "ledyba", "ledian", "spinarak", "ariados", "crobat", "chinchou",
    "lanturn", "pichu", "cleffa", "igglybuff", "togepi", "togetic", "natu", "xatu", "mareep", "flaaffy",
    "ampharos", "bellossom", "marill", "azumarill", "sudowoodo", "politoed", "hoppip", "skiploom", "jumpluff", "aipom",
    "sunkern", "sunflora", "yanma", "wooper", "quagsire", "espeon", "umbreon", "murkrow", "slowking", "misdreavus",
    "unown", "wobbuffet", "girafarig", "pineco", "forretress", "dunsparce", "gligar", "steelix", "snubbull", "granbull",
    "qwilfish", "scizor", "shuckle", "heracross", "sneasel", "teddiursa", "ursaring", "slugma", "magcargo", "swinub",
    "piloswine", "corsola", "remoraid", "octillery", "delibird", "mantine", "skarmory", "houndour", "houndoom", "kingdra",
    "phanpy", "donphan", "porygon2", "stantler", "smeargle", "tyrogue", "hitmontop", "smoochum", "elekid", "magby",
    "miltank", "blissey", "raikou", "entei", "suicune", "larvitar", "pupitar", "tyranitar", "lugia", "hooh",
    "celebi", "treecko", "grovyle", "sceptile", "torchic", "combusken", "blaziken", "mudkip", "marshtomp", "swampert",
    "poochyena", "mightyena", "zigzagoon", "linoone", "wurmple", "silcoon", "beautifly", "cascoon", "dustox", "lotad",
    "lombre", "ludicolo", "seedot", "nuzleaf", "shiftry", "taillow", "swellow", "wingull", "pelipper", "ralts",
    "kirlia", "gardevoir", "surskit", "masquerain", "shroomish", "breloom", "slakoth", "vigoroth", "slaking", "nincada",
    "ninjask", "shedinja", "whismur", "loudred", "exploud", "makuhita", "hariyama", "azurill", "nosepass", "skitty",
    "delcatty", "sableye", "mawile", "aron", "lairon", "aggron", "meditite", "medicham", "electrike", "manectric",
    "plusle", "minun", "volbeat", "illumise", "roselia", "gulpin", "swalot", "carvanha", "sharpedo", "wailmer",
    "wailord", "numel", "camerupt", "torkoal", "spoink", "grumpig", "spinda", "trapinch", "vibrava", "flygon",
    "cacnea", "cacturne", "swablu", "altaria", "zangoose", "seviper", "lunatone", "solrock", "barboach", "whiscash",
    "corphish", "crawdaunt", "baltoy", "claydol", "lileep", "cradily", "anorith", "armaldo", "feebas", "milotic",
    "castform", "kecleon", "shuppet", "banette", "duskull", "dusclops", "tropius", "chimecho", "absol", "wynaut",
    "snorunt", "glalie", "spheal", "sealeo", "walrein", "clamperl", "huntail", "gorebyss", "relicanth", "luvdisc",
    "bagon", "shelgon", "salamence", "beldum", "metang", "metagross", "regirock", "regice", "registeel", "latias",
    "latios", "kyogre", "groudon", "rayquaza", "jirachi", "deoxys", "turtwig", "grotle", "torterra", "chimchar",
    "monferno", "infernape", "piplup", "prinplup", "empoleon", "starly", "staravia", "staraptor", "bidoof", "bibarel",
    "kricketot", "kricketune", "shinx", "luxio", "luxray", "budew", "roserade", "cranidos", "rampardos", "shieldon",
    "bastiodon", "burmy", "wormadam", "mothim", "combee", "vespiquen", "pachirisu", "buizel", "floatzel", "cherubi",
    "cherrim", "shellos", "gastrodon", "ambipom", "drifloon", "drifblim", "buneary", "lopunny", "mismagius", "honchkrow",
    "glameow", "purugly", "chingling", "stunky", "skuntank", "bronzor", "bronzong", "bonsly", "mimejr", "happiny",
    "chatot", "spiritomb", "gible", "gabite", "garchomp", "munchlax", "riolu", "lucario", "hippopotas", "hippowdon",
    "skorupi", "drapion", "croagunk", "toxicroak", "carnivine", "finneon", "lumineon", "mantyke", "snover", "abomasnow",
    "weavile", "magnezone", "lickilicky", "rhyperior", "tangrowth", "electivire", "magmortar", "togekiss", "yanmega", "leafeon",
    "glaceon", "gliscor", "mamoswine", "porygonz", "gallade", "probopass", "dusknoir", "froslass", "rotom", "uxie",
    "mesprit", "azelf", "dialga", "palkia", "heatran", "regigigas", "giratina", "cresselia", "phione", "manaphy",
    "darkrai", "shaymin", "arceus",
];

/// "NIDORAN♀" -> "nidoranf", "Mr. Mime" -> "mrmime", "FARFETCH'D" -> "farfetchd".
fn key(name: &str) -> String {
    name.chars()
        .flat_map(|c| match c {
            '♀' => Some('f'),
            '♂' => Some('m'),
            c if c.is_alphanumeric() => Some(c.to_ascii_lowercase()),
            _ => None,
        })
        .collect()
}

/// A species' national dex number, from its name in any of the games.
pub fn dex_number(species: &str) -> Option<u16> {
    let k = key(species);
    NAMES.iter().position(|n| *n == k).map(|i| i as u16 + 1)
}

/// Textures of one egui context (the window's, or a graphic's being exported), by dex number:
/// made the first time each is drawn there; `None` if there is no picture.
type Textures = std::sync::Arc<Mutex<HashMap<u16, Option<egui::TextureHandle>>>>;

fn texture(ctx: &egui::Context, dex: u16) -> Option<egui::TextureHandle> {
    let cache: Textures = ctx.data_mut(|d| d.get_temp_mut_or_default::<Textures>(egui::Id::new("sprite-textures")).clone());
    cache
        .lock()
        .unwrap()
        .entry(dex)
        .or_insert_with(|| {
            let bytes = SPRITES.iter().find(|(n, _)| *n == dex)?.1;
            let img = image::load_from_memory_with_format(bytes, image::ImageFormat::WebP).ok()?.to_rgba8();
            let size = [img.width() as usize, img.height() as usize];
            let color = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
            Some(ctx.load_texture(format!("sprite-{dex}"), color, egui::TextureOptions::LINEAR))
        })
        .clone()
}

/// The species' picture as a texture, to paint by hand (the faded art behind a headline).
pub fn texture_id(ctx: &egui::Context, species: &str) -> Option<egui::TextureId> {
    dex_number(species).and_then(|d| texture(ctx, d)).map(|t| t.id())
}

/// The species' picture trimmed to its visible pixels, as STP's tables and headlines show it:
/// the texture, the part of it to draw (in UV), and that part's width over its height.
pub fn trimmed(ctx: &egui::Context, species: &str) -> Option<(egui::TextureId, egui::Rect, f32)> {
    static BOXES: LazyLock<Mutex<HashMap<u16, Option<(egui::Rect, f32)>>>> = LazyLock::new(Default::default);
    let dex = dex_number(species)?;
    let tex = texture(ctx, dex)?;
    let (uv, aspect) = (*BOXES.lock().unwrap().entry(dex).or_insert_with(|| {
        let bytes = SPRITES.iter().find(|(n, _)| *n == dex)?.1;
        let img = image::load_from_memory_with_format(bytes, image::ImageFormat::WebP).ok()?.to_rgba8();
        // STP counts a pixel as visible above alpha 24.
        let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
        for (x, y, p) in img.enumerate_pixels() {
            if p[3] > 24 {
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
            }
        }
        if x0 >= x1 || y0 >= y1 {
            return None;
        }
        let (w, h) = (img.width() as f32, img.height() as f32);
        Some((egui::Rect::from_min_max(egui::pos2(x0 as f32 / w, y0 as f32 / h), egui::pos2(x1 as f32 / w, y1 as f32 / h)), (x1 - x0) as f32 / (y1 - y0) as f32))
    }))?;
    Some((tex.id(), uv, aspect))
}

/// The species' picture in a `size` square; the square is left empty when there is none, so rows
/// line up either way.
pub fn show(ui: &mut egui::Ui, species: &str, size: f32) -> egui::Response {
    match dex_number(species).and_then(|d| texture(ui.ctx(), d)) {
        Some(t) => ui.add(egui::Image::new((t.id(), egui::vec2(size, size)))),
        None => ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover()).1,
    }
}

/// The species' colour, from its picture: the run colour the app takes on (see
/// `theme::set_accent`). Worked out once per species.
pub fn art_colour(species: &str) -> Option<egui::Color32> {
    static COLOURS: LazyLock<Mutex<HashMap<u16, Option<egui::Color32>>>> = LazyLock::new(Default::default);
    let dex = dex_number(species)?;
    *COLOURS.lock().unwrap().entry(dex).or_insert_with(|| {
        let bytes = SPRITES.iter().find(|(n, _)| *n == dex)?.1;
        let img = image::load_from_memory_with_format(bytes, image::ImageFormat::WebP).ok()?.to_rgba8();
        prominent_colour(&image::imageops::thumbnail(&img, 120, 120))
    })
}

/// ScottsThoughtsData's `prominent_colour`: the most common colour in the art, ignoring the
/// transparent background, the black outlines, white highlights and greys, so a mostly-purple
/// Pokémon comes out purple. Shading across one body colour stays one group (hues in 18 bins);
/// mostly grey art is grouped by brightness instead. The group's average, its saturation x1.2.
fn prominent_colour(img: &image::RgbaImage) -> Option<egui::Color32> {
    let pixels: Vec<[f32; 3]> = img.pixels().filter(|p| p[3] > 127).map(|p| [p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0]).collect();
    if pixels.is_empty() {
        return None;
    }
    let hsv: Vec<[f32; 3]> = pixels.iter().map(|&p| rgb_to_hsv(p)).collect();
    let coloured = hsv.iter().filter(|h| h[1] > 0.15 && h[2] > 0.2).count();
    let grey = (coloured as f32) < pixels.len() as f32 * 0.05;
    let key = |h: &[f32; 3]| -> Option<usize> {
        if grey {
            (h[2] > 0.15).then(|| (h[2] * 8.0).floor() as usize)
        } else {
            (h[1] > 0.15 && h[2] > 0.2).then(|| (h[0] * 18.0).floor() as usize % 18)
        }
    };
    let mut counts = [0usize; 19];
    for h in &hsv {
        if let Some(k) = key(h) {
            counts[k.min(18)] += 1;
        }
    }
    let biggest = (0..counts.len()).max_by_key(|&k| counts[k])?;
    let mut sum = [0.0f32; 3];
    let mut n = 0.0;
    for (p, h) in pixels.iter().zip(&hsv) {
        if key(h).map(|k| k.min(18)) == Some(biggest) {
            for c in 0..3 {
                sum[c] += p[c];
            }
            n += 1.0;
        }
    }
    if n == 0.0 {
        return None;
    }
    let [h, s, v] = rgb_to_hsv([sum[0] / n, sum[1] / n, sum[2] / n]);
    let [r, g, b] = hsv_to_rgb([h, (s * 1.2).min(1.0), v]);
    let byte = |x: f32| (x * 255.0).round().clamp(0.0, 255.0) as u8;
    Some(egui::Color32::from_rgb(byte(r), byte(g), byte(b)))
}

/// Hue, saturation and value, each 0 to 1 (as Python's `colorsys`).
fn rgb_to_hsv([r, g, b]: [f32; 3]) -> [f32; 3] {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let s = if max > 0.0 { d / max } else { 0.0 };
    if d == 0.0 {
        return [0.0, s, max];
    }
    let h = if max == r {
        ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    [h / 6.0, s, max]
}

fn hsv_to_rgb([h, s, v]: [f32; 3]) -> [f32; 3] {
    let i = (h * 6.0).floor();
    let f = h * 6.0 - i;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    match i as i32 % 6 {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The run colour is the art's own: Nidoking comes out purple, Charmander orange, Squirtle
    /// blue.
    #[test]
    fn art_colours_are_the_body_colour() {
        let hue = |name: &str| {
            let c = art_colour(name).unwrap();
            rgb_to_hsv([c.r() as f32 / 255.0, c.g() as f32 / 255.0, c.b() as f32 / 255.0])[0] * 360.0
        };
        let nidoking = hue("NIDOKING");
        assert!((250.0..320.0).contains(&nidoking), "Nidoking {nidoking}");
        let charmander = hue("Charmander");
        assert!((0.0..50.0).contains(&charmander), "Charmander {charmander}");
        let squirtle = hue("Squirtle");
        assert!((170.0..230.0).contains(&squirtle), "Squirtle {squirtle}");
        assert_eq!(art_colour("MISSINGNO."), None);
    }

    #[test]
    fn names_from_every_game_find_their_picture() {
        for (name, dex) in [("GLOOM", 44), ("NIDORAN♀", 29), ("NIDORAN♂", 32), ("MR.MIME", 122), ("FARFETCH'D", 83), ("HO-OH", 250), ("Porygon-Z", 474), ("Arceus", 493)] {
            assert_eq!(dex_number(name), Some(dex), "{name}");
            assert!(SPRITES.iter().any(|(n, _)| *n == dex), "no picture for #{dex}");
        }
        assert_eq!(dex_number("MISSINGNO."), None);
        assert_eq!(SPRITES.len(), 493);
    }

    #[test]
    fn pictures_decode() {
        let bytes = SPRITES.iter().find(|(n, _)| *n == 44).unwrap().1;
        let img = image::load_from_memory_with_format(bytes, image::ImageFormat::WebP).unwrap();
        assert!(img.width() > 0 && img.height() > 0);
    }
}
