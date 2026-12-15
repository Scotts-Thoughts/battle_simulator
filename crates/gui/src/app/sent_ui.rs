//! Your Pokémon sent from the running XP router (`router_link`): it goes into the loaded battle as
//! if typed in on 2 Configure, or waits there for a battle it fits (the same generation).

use super::{App, Instant, Screen};
use crate::form::display_name;
use crate::mon_edit;
use crate::router_link::{self, Incoming, Reply};
use crate::theme;
use crate::theme::Bold;
use route::sent::Sent;
use sim::prepare::Prepared;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Weak};

/// The way in from the router, and a Pokémon from it that no loaded battle could take yet.
#[derive(Default)]
pub(super) struct RouterLink {
    rx: Option<Receiver<Incoming>>,
    waiting: Option<Waiting>,
}

struct Waiting {
    sent: Sent,
    /// Why it isn't in the loaded battle (`None`: there is no battle, or it is loading).
    why: Option<String>,
    /// The battle it was last tried on, so each is tried once.
    tried: Weak<Prepared>,
}

impl App {
    /// Let the router find this window and send your Pokémon to it.
    pub fn listen_for_router(&mut self, ctx: &egui::Context) {
        self.router_link.rx = Some(router_link::start(router_link::PORT, ctx.clone()));
    }

    #[cfg(test)]
    pub(super) fn listen_on(&mut self, listener: std::net::TcpListener, ctx: &egui::Context) {
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || router_link::serve(listener, tx, ctx));
        self.router_link.rx = Some(rx);
    }

    /// Take what the router sent, and try a waiting Pokémon on a battle that has loaded since.
    pub(super) fn poll_router(&mut self, ctx: &egui::Context) {
        while let Some(Incoming { sent, reply }) = self.router_link.rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.router_link.waiting = Some(Waiting { sent, why: None, tried: Weak::new() });
            let _ = reply.send(self.place_waiting());
            self.screen = Screen::Configure;
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        let untried = |p: &Arc<Prepared>| self.router_link.waiting.as_ref().is_some_and(|w| w.tried.as_ptr() != Arc::as_ptr(p));
        if self.loading.is_none() && self.prepared.as_ref().is_some_and(untried) {
            self.place_waiting();
        }
    }

    /// Put the waiting Pokémon in the loaded battle, if it fits; what came of it.
    fn place_waiting(&mut self) -> Reply {
        let Some(mut w) = self.router_link.waiting.take() else { return Reply { applied: false, message: String::new() } };
        let name = w.sent.name();
        let ready = if self.loading.is_none() { self.game.clone().zip(self.prepared.clone()) } else { None };
        let Some((game, p)) = ready else {
            let message = if self.loading.is_some() { format!("{name} goes in once the battle has loaded") } else { format!("{name} is waiting: load a battle to put it in") };
            self.router_link.waiting = Some(w);
            self.say(message.clone());
            return Reply { applied: false, message };
        };
        // The party members left out stay out.
        let benched = self.mon.as_ref().map(|m| m.benched.clone()).unwrap_or_default();
        let placed = match &p.lead {
            Some(lead) => w.sent.config(&game, lead).map(|(cfg, notes)| (Some(sim::edit::MonConfig { benched, ..cfg }).filter(|c| c != lead), notes)),
            None => Err(anyhow::anyhow!("this battle's Pokémon can't be changed")),
        };
        match placed {
            Ok((mon, notes)) => {
                // As an edit on 2 Configure: prepared again (after a run in progress) and kept in
                // the variant being edited.
                self.mon = mon;
                mon_edit::save_for(&self.state, self.mon.as_ref());
                self.mon_changed = Some(Instant::now());
                let mut message = format!("{name} from the router is in the battle against {} {}", display_name(&p.info.class_name), display_name(&p.info.trainer_name));
                for n in notes {
                    message += &format!("; {n}");
                }
                self.say(message.clone());
                Reply { applied: true, message }
            }
            Err(e) => {
                let message = format!("{name} is waiting for a battle it fits: {e:#}");
                w.why = Some(format!("{e:#}"));
                w.tried = Arc::downgrade(&p);
                self.router_link.waiting = Some(w);
                self.say(message.clone());
                Reply { applied: false, message }
            }
        }
    }

    /// 2 Configure, at the top: the Pokémon waiting for a battle, if there is one.
    pub(super) fn waiting_card(&mut self, ui: &mut egui::Ui) {
        let Some(w) = &self.router_link.waiting else { return };
        let mut discard = false;
        let mut load = false;
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("From the router").bold().size(13.0));
                theme::pill(ui, "waiting for a battle", theme::WARN, theme::WARN_BG);
                let before = if w.sent.before.is_empty() { String::new() } else { format!(", before {}", w.sent.before) };
                ui.label(egui::RichText::new(format!("{} ({}{before})", w.sent.name(), w.sent.version)).color(theme::TEXT2));
            });
            let why = match &w.why {
                Some(why) => format!("Not in the loaded battle: {why}. It goes into the next battle you load that it fits."),
                None => "It goes into the next battle you load: a save state, a replay's battle or a new battle.".to_string(),
            };
            ui.label(egui::RichText::new(why).size(12.5).color(theme::MUTED));
            ui.horizontal(|ui| {
                load = ui.add(theme::ghost("1 Load")).on_hover_text("Choose the battle").clicked();
                discard = ui.add(theme::ghost("Discard")).on_hover_text("Forget the Pokémon the router sent").clicked();
            });
        });
        ui.add_space(4.0);
        if load {
            self.screen = Screen::Load;
        }
        if discard {
            self.router_link.waiting = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{PathOverrides, PathBuf, load_game_and_state};
    use super::*;
    use crate::prefs;
    use sim::game::{Game, GameKind, GamePaths};
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::time::Duration;

    /// Post `body` as the router does while the app keeps drawing; the answer.
    fn post(app: &mut App, ctx: &egui::Context, port: u16, body: &str) -> serde_json::Value {
        let request = format!("POST /pokemon HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
        let client = std::thread::spawn(move || {
            let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
            s.write_all(request.as_bytes()).unwrap();
            let mut text = String::new();
            s.read_to_string(&mut text).unwrap();
            serde_json::from_str(text.split_once("\r\n\r\n").unwrap().1).unwrap()
        });
        while !client.is_finished() {
            app.poll_router(ctx);
            std::thread::sleep(Duration::from_millis(5));
        }
        client.join().unwrap()
    }

    fn mon(generation: u8, species: &str, moves: [&str; 4]) -> String {
        serde_json::json!({
            "version": "Red", "generation": generation, "before": "Rival 3",
            "pokemon": { "species": species, "level": 40, "exp": 64_100, "moves": moves, "pp_ups": [0, 0, 0, 0], "ivs": [15, 15, 15, 15, 15, 15],
                "evs_counted": [5000, 5000, 5000, 5000, 5000, 5000], "evs": [6000, 6000, 6000, 6000, 6000, 6000], "held_item": null, "ability": "", "nature": null },
            "pp": [3, null, null, null],
        })
        .to_string()
    }

    /// Finish loading, and the preparing again an edit brings.
    fn settle(app: &mut App, ctx: &egui::Context) {
        let started = Instant::now();
        while (app.loading.is_some() || app.mon_changed.is_some()) && started.elapsed() < Duration::from_secs(120) {
            app.poll_loading();
            app.poll_router(ctx);
            app.apply_mon_changes(ctx);
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(app.setup_error, None);
    }

    /// With no battle the Pokémon waits and goes into the one that loads; one from another
    /// generation waits beside it; another species that fits goes straight in.
    #[test]
    fn a_pokemon_from_the_router_goes_into_the_battle() {
        let dir = prefs::use_temp_dir().join("sent");
        std::fs::create_dir_all(&dir).unwrap();
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut app = App::new(PathOverrides::default());
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        app.listen_on(listener, &ctx);
        let nidoking = mon(1, "Nidoking", ["Earthquake", "Horn Drill", "", ""]);
        let r = post(&mut app, &ctx, port, &nidoking);
        assert_eq!((r["ok"].as_bool(), r["applied"].as_bool()), (Some(true), Some(false)), "{r}");
        assert!(app.screen == Screen::Configure && app.router_link.waiting.is_some());
        assert_eq!(post(&mut app, &ctx, port, "{}")["ok"].as_bool(), Some(false));

        let Ok(game) = Game::load(&GamePaths::for_game(GameKind::Red)) else { return };
        let base = game.backend.new_game(game.default_machine_kind()).unwrap();
        let spec = sim::backend::FixtureSpec { mons: vec!["Nidoking:65:Earthquake,Thunderbolt,Ice Beam,Body Slam".into()], trainer: Some("43:1".into()), badges: true, badge_count: None };
        let state: PathBuf = dir.join("red.save_state");
        std::fs::write(&state, game.backend.fixture(&base, &spec).unwrap()).unwrap();
        app.state = state.display().to_string();
        app.finish_load(load_game_and_state(PathOverrides::default(), Some(Arc::new(game)), app.state.clone(), true, vec![emu::Buttons::A], None));
        app.poll_router(&ctx);
        assert!(app.router_link.waiting.is_none());
        settle(&mut app, &ctx);
        let me = app.prepared.as_ref().unwrap().info.me.clone();
        assert_eq!((me.level, me.pp, me.moves[2]), (40, [3, 5, 0, 0], 0));

        let r = post(&mut app, &ctx, port, &mon(4, "Infernape", ["Tackle", "", "", ""]));
        assert!(r["applied"] == false && r["message"].as_str().unwrap().contains("Generation 4"), "{r}");
        assert!(app.router_link.waiting.is_some());
        let r = post(&mut app, &ctx, port, &mon(1, "Snorlax", ["Body Slam", "Rest", "", ""]));
        assert_eq!(r["applied"].as_bool(), Some(true), "{r}");
        assert!(app.router_link.waiting.is_none());
        settle(&mut app, &ctx);
        let me = app.prepared.as_ref().unwrap().info.me.clone();
        assert_eq!((me.species_name.as_str(), me.level, me.hp), ("SNORLAX", 40, me.max_hp));
    }

    /// The app without its window, for the router's own test to send to (`XPR_TEST_SIM_PORT`):
    /// `SENT_STATE` is the battle, `SENT_PORT` where to listen, `SENT_OUT` the folder for a picture
    /// of 2 Configure before a battle is loaded and one with the Pokémon in it.
    #[test]
    #[ignore]
    fn host_for_the_router() {
        prefs::use_temp_dir();
        let (Ok(state), Ok(port), Ok(out)) = (std::env::var("SENT_STATE"), std::env::var("SENT_PORT"), std::env::var("SENT_OUT")) else { return };
        let out = PathBuf::from(out);
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut renderer = crate::export::Renderer::new().unwrap();
        let mut app = App::new(PathOverrides::default());
        app.listen_on(TcpListener::bind(("127.0.0.1", port.parse().unwrap())).unwrap(), &ctx);
        let started = Instant::now();
        while app.router_link.waiting.is_none() && started.elapsed() < Duration::from_secs(120) {
            app.poll_router(&ctx);
            std::thread::sleep(Duration::from_millis(20));
        }
        let mut shot = |app: &mut App, name: &str| renderer.render(&ctx, egui::vec2(1400.0, 900.0), 1.0, 3, false, |ctx| app.frame(ctx)).save(out.join(name)).unwrap();
        shot(&mut app, "waiting.png");
        app.state = state;
        app.load_setup();
        settle(&mut app, &ctx);
        shot(&mut app, "applied.png");
        println!("{:#?}", app.mon);
    }
}
