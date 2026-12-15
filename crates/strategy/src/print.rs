//! Writing a strategy back out as `.strat` text (what the GUI's form builder produces). The
//! output parses back to the same syntax tree.

use crate::ast::*;
use std::fmt::{self, Display, Write};

fn move_name(m: &MoveRef) -> &str {
    &m.name
}

/// A move to use: `Move`, or `Mimic(Move)`.
fn action_name(m: &MoveRef) -> String {
    match &m.copies {
        Some(c) => format!("{}({})", m.name, c.name),
        None => m.name.clone(),
    }
}

/// A move name as an argument to `==`: quoted if it has spaces.
fn move_value(m: &MoveRef) -> String {
    if m.name.contains(' ') { format!("\"{}\"", m.name) } else { m.name.clone() }
}

impl Flag {
    pub fn name(self) -> &'static str {
        match self {
            Flag::Reflect => "reflect",
            Flag::LightScreen => "light_screen",
            Flag::Safeguard => "safeguard",
            Flag::Spikes => "spikes",
            Flag::Confused => "confused",
            Flag::Attracted => "attracted",
            Flag::Cursed => "cursed",
            Flag::Encored => "encored",
            Flag::Disabled => "disabled",
            Flag::Seeded => "seeded",
            Flag::Substitute => "substitute",
            Flag::Toxic => "toxic",
            Flag::Nightmare => "nightmare",
            Flag::PerishSong => "perish_song",
            Flag::Identified => "identified",
            Flag::Recharging => "recharging",
            Flag::FocusEnergy => "focus_energy",
            Flag::Mist => "mist",
            Flag::Protected => "protected",
            Flag::Flinched => "flinched",
            Flag::Trapped => "trapped",
            Flag::StealthRock => "stealth_rock",
            Flag::ToxicSpikes => "toxic_spikes",
            Flag::Tailwind => "tailwind",
            Flag::LuckyChant => "lucky_chant",
            Flag::Gravity => "gravity",
            Flag::TrickRoom => "trick_room",
            Flag::HealBlock => "heal_block",
            Flag::Embargo => "embargo",
            Flag::MagnetRise => "magnet_rise",
            Flag::AquaRing => "aqua_ring",
            Flag::Ingrain => "ingrain",
            Flag::Taunted => "taunted",
            Flag::Bound => "bound",
            Flag::Charging => "charging",
            Flag::SemiInvulnerable => "semi_invulnerable",
        }
    }

    pub const ALL: [Flag; 36] = [
        Flag::Reflect,
        Flag::LightScreen,
        Flag::Safeguard,
        Flag::Spikes,
        Flag::Confused,
        Flag::Attracted,
        Flag::Cursed,
        Flag::Encored,
        Flag::Disabled,
        Flag::Seeded,
        Flag::Substitute,
        Flag::Toxic,
        Flag::Nightmare,
        Flag::PerishSong,
        Flag::Identified,
        Flag::Recharging,
        Flag::FocusEnergy,
        Flag::Mist,
        Flag::Protected,
        Flag::Flinched,
        Flag::Trapped,
        Flag::StealthRock,
        Flag::ToxicSpikes,
        Flag::Tailwind,
        Flag::LuckyChant,
        Flag::Gravity,
        Flag::TrickRoom,
        Flag::HealBlock,
        Flag::Embargo,
        Flag::MagnetRise,
        Flag::AquaRing,
        Flag::Ingrain,
        Flag::Taunted,
        Flag::Bound,
        Flag::Charging,
        Flag::SemiInvulnerable,
    ];
}

impl WeatherKind {
    pub fn name(self) -> &'static str {
        match self {
            WeatherKind::None => "none",
            WeatherKind::Rain => "rain",
            WeatherKind::Sun => "sun",
            WeatherKind::Sand => "sand",
            WeatherKind::Hail => "hail",
            WeatherKind::Fog => "fog",
        }
    }
}

/// An enemy mon as a condition's argument: `#3`, or the species, quoted if it has characters a
/// condition cannot hold as they are (`"Nidoran♀"`).
fn foe_arg(t: &Target) -> String {
    match t {
        Target::Species(s) if !s.chars().all(|c| c.is_alphanumeric() || " _'-".contains(c)) => format!("\"{s}\""),
        t => t.to_string(),
    }
}

fn who(w: Who) -> &'static str {
    match w {
        Who::Me => "my",
        Who::Foe => "foe",
    }
}

fn quantity(q: &Quantity, other_is_stage: bool) -> String {
    match q {
        Quantity::Literal(v) if other_is_stage && *v >= 0 => format!("+{v}"),
        Quantity::Literal(v) => v.to_string(),
        Quantity::Hp(w) => format!("{}.hp", who(*w)),
        Quantity::HpPercent(w) => format!("{}.hp%", who(*w)),
        Quantity::MaxHp(w) => format!("{}.max_hp", who(*w)),
        Quantity::Stage(w, s) => format!("{}.{}", who(*w), s.name()),
        Quantity::Pp(m) => format!("my.pp({})", move_name(m)),
        Quantity::FoePp(m) => format!("foe.pp({})", move_name(m)),
        Quantity::WeatherTurns => "weather_turns".into(),
        Quantity::Turn => "turn".into(),
        Quantity::TurnsHere => "turns_here".into(),
        Quantity::Level(w) => format!("{}.level", who(*w)),
        Quantity::FoesLeft => "foes_left".into(),
    }
}

fn prec(e: &Expr) -> u8 {
    match e {
        Expr::Or(..) => 1,
        Expr::And(..) => 2,
        Expr::Not(..) => 3,
        _ => 4,
    }
}

fn wrap(e: &Expr, min: u8) -> String {
    if prec(e) < min { format!("({e})") } else { e.to_string() }
}

impl Display for Expr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Expr::Or(a, b) => write!(f, "{} or {}", wrap(a, 1), wrap(b, 2)),
            Expr::And(a, b) => write!(f, "{} and {}", wrap(a, 2), wrap(b, 3)),
            Expr::Not(a) => write!(f, "not {}", wrap(a, 3)),
            Expr::Cmp(a, op, b) => {
                let stage = |q: &Quantity| matches!(q, Quantity::Stage(..));
                write!(f, "{} {} {}", quantity(a, stage(b)), op.symbol(), quantity(b, stage(a)))
            }
            Expr::StatusIs(w, s) => write!(f, "{}.status == {}", who(*w), s.name()),
            Expr::WeatherIs(k) => write!(f, "weather == {}", k.name()),
            Expr::Flag(w, fl) => write!(f, "{}.{}", who(*w), fl.name()),
            Expr::LastMoveIs(w, m) => write!(f, "{}.last_move == {}", who(*w), move_value(m)),
            Expr::Used(w, m) => write!(f, "{}.used({})", who(*w), move_name(m)),
            Expr::InKoRange { mv, crit } => {
                write!(f, "in_ko_range({}{})", mv.as_ref().map(move_name).unwrap_or("any"), if *crit { ", crit" } else { "" })
            }
            Expr::CanKo { mv, crit, chance } => {
                let name = if *chance >= 100 { "always_kos" } else { "can_ko" };
                write!(f, "{name}({}{}", move_name(mv), if *crit { ", crit" } else { "" })?;
                if (1..100).contains(chance) {
                    write!(f, ", {chance}%")?;
                }
                write!(f, ")")
            }
            Expr::Outspeeds(Who::Me) => write!(f, "outspeeds"),
            Expr::Outspeeds(Who::Foe) => write!(f, "foe.outspeeds"),
            Expr::FoeIs(t) => write!(f, "foe.is({})", foe_arg(t)),
            Expr::FoeAlive(t) => write!(f, "alive({})", foe_arg(t)),
            Expr::FoeJustIn => write!(f, "foe.just_in"),
            Expr::Knows(m) => write!(f, "knows({})", move_name(m)),
            Expr::Mimicked(None) => write!(f, "mimicked"),
            Expr::Mimicked(Some(m)) => write!(f, "mimicked({})", move_name(m)),
            Expr::Const(b) => write!(f, "{b}"),
        }
    }
}

impl Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let m = self.moves().map(action_name).collect::<Vec<_>>().join(" / ");
        match &self.repeat {
            Repeat::Once => write!(f, "{m}"),
            Repeat::Times(n) => write!(f, "{m} x{n}"),
            Repeat::Until(e) => write!(f, "{m} until {e}"),
            Repeat::UntilKo => write!(f, "{m} until KO"),
            Repeat::ToStage(_, None, n) => write!(f, "{m} to {n:+}"),
            Repeat::ToStage(Who::Me, Some(s), n) => write!(f, "{m} to {} {n:+}", s.name()),
            Repeat::ToStage(Who::Foe, Some(s), n) => write!(f, "{m} to foe.{} {n:+}", s.name()),
        }?;
        if self.retrap {
            write!(f, " retrap")?;
        }
        Ok(())
    }
}

impl Display for Interrupt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}when {}: {}", if self.off { "off " } else { "" }, self.cond, action_name(&self.action))
    }
}

impl Display for Section {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let steps: Vec<String> = self.steps.iter().map(|s| s.to_string()).collect();
        // Steps with conditions go one per line; plain ones share a line.
        let simple = self.steps.iter().all(|s| !matches!(s.repeat, Repeat::Until(_)));
        if self.interrupts.is_empty() && self.fallback.is_none() && self.lose.is_empty() && simple {
            return writeln!(f, "{}: {}", self.target, steps.join(", "));
        }
        // The plan first, then the interrupts that can break into it.
        writeln!(f, "{}:", self.target)?;
        if simple {
            writeln!(f, "  {}", steps.join(", "))?;
        } else {
            for s in &steps {
                writeln!(f, "  {s}")?;
            }
        }
        for i in &self.interrupts {
            writeln!(f, "  {i}")?;
        }
        if let Some(fb) = &self.fallback {
            writeln!(f, "  fallback: {}", action_name(fb))?;
        }
        for r in &self.lose {
            writeln!(f, "  lose when {}", r.cond)?;
        }
        Ok(())
    }
}

impl Display for LearnRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.slot {
            LearnSlot::Over(old) => write!(f, "learn {} over {}", self.mv.name, old.name),
            LearnSlot::Slot(n) => write!(f, "learn {} in slot {n}", self.mv.name),
            LearnSlot::Skip => write!(f, "don't learn {}", self.mv.name),
        }
    }
}

impl Display for Strategy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for r in &self.learn {
            writeln!(f, "{r}")?;
        }
        for r in &self.lose {
            writeln!(f, "lose when {}", r.cond)?;
        }
        for i in &self.interrupts {
            writeln!(f, "{i}")?;
        }
        for s in &self.sections {
            write!(f, "{s}")?;
        }
        Ok(())
    }
}

/// The comment lines at the top of a strategy file (kept when the form rewrites the text).
pub fn leading_comments(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        let t = line.trim_start();
        if t.starts_with('#') && !t[1..].starts_with(|c: char| c.is_ascii_digit()) || t.is_empty() {
            let _ = writeln!(out, "{line}");
        } else {
            break;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::parse::parse;

    fn strip_lines(mut s: crate::ast::Strategy) -> crate::ast::Strategy {
        for r in &mut s.lose {
            r.line = 0;
        }
        for i in &mut s.interrupts {
            i.line = 0;
        }
        for r in &mut s.learn {
            r.line = 0;
        }
        for sec in &mut s.sections {
            sec.line = 0;
            for i in &mut sec.interrupts {
                i.line = 0;
            }
            for r in &mut sec.lose {
                r.line = 0;
            }
            for st in &mut sec.steps {
                st.line = 0;
            }
        }
        s
    }

    #[test]
    fn round_trips() {
        let texts = [
            "Pikachu:\n  when in_ko_range(Thunder): Rest\n  when my.atk < +2 and foe.used(Charm): Curse\n  Attract, Curse to +2, Return\nEspeon: Return\nSnorlax:\n  when paralyzed or in_ko_range(Body Slam): Rest\n  Curse to +6\n  Curse until not foe.reflect\n  Return\n",
            "Venusaur: Return, Rain Dance, Return, Return\nCharizard: Thunder until KO\n#3: Thunder x2\ndefault: Return\n",
            "Snorlax:\n  when (my.hp% < 50 or foe.status == slp) and not weather == rain: Rest\n  when foe.last_move != \"Body Slam\" and in_ko_range(any, crit): Rest\n  Curse to atk +6\n  fallback: Return\n",
            "Snorlax:\n  Curse to +6, Return\n  off when my.hp% < 50: Rest\n  when foe.used(Charm): Curse\n",
            "Espeon:\n  when always_kos(Return, crit) and my.pp(Return) > 0 and turns_here >= 2: Return\n  Return\n",
            "Espeon:\n  when can_ko(Return, crit, 50%) or can_ko(Return, 75%): Return\n  Return\n",
            "Espeon:\n  when outspeeds and can_ko(Return): Return\n  when foe.outspeeds and in_ko_range(any): Rest\n  Return\n",
            "Ho-Oh:\n  Curse until foe.pp(Sunny Day) == 0 and weather != sun or weather == sun and weather_turns == 1\n  Return\n",
            "Venusaur:\n  Curse / Protect until foe.pp(Sunny Day) == 0 and weather == none\n  Leech Seed / Protect / Toxic x2, Return\n",
            "lose when my.hp% < 50 or my.flinched\nVenusaur:\n  Return\n  lose when foe.used(Sunny Day)\n  lose when my.spd <= -2\ndefault: Return\n",
            "lose when my.hp% < 25\nwhen in_ko_range(any): Rest\noff when foe.used(Charm): Curse\nVenusaur:\n  when my.hp% < 50: Rest\n  Return\ndefault: Return\n",
            "learn Thunderbolt over Tail Whip\nlearn Thunder in slot 2\ndon't learn Light Screen\nwhen my.pp(Thunderbolt) > 0: Thunderbolt\ndefault: Thunder Shock\n",
        ];
        for t in texts {
            let a = strip_lines(parse(t).unwrap());
            let printed = a.to_string();
            let b = strip_lines(parse(&printed).unwrap_or_else(|e| panic!("{e}\n{printed}")));
            assert_eq!(a, b, "\n{printed}");
        }
    }
}
