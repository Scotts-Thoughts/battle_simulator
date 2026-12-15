//! Parser for `.strat` files.
//!
//! ```text
//! # Nidorina vs Red
//! Pikachu:
//!   Attract, Curse to +2, Return
//!   when in_ko_range(Thunder): Rest
//!   when my.atk < +2 and foe.used(Charm): Curse
//! Espeon:    Return
//! default:   Return
//! ```
//!
//! A line ending in `Name:` (or `Name: steps`) at the start of a line opens a section; indented
//! lines continue it. `when <condition>: Move` adds an interrupt (after the steps or before
//! them; `off when ...` keeps one but turns it off; before the first section: whichever enemy is
//! out), `fallback: Move` sets the fallback move, `lose when <condition>` counts the battle as
//! lost when the condition holds (before the first section: whichever enemy is out), anything
//! else is a comma-separated list of steps. `#` starts a comment, except `#3:` which names an
//! enemy party slot. Before the first section, `learn Move over Move`, `learn Move in slot N` and
//! `don't learn Move` say what to do when a level-up offers a move with every slot full.

use crate::ast::*;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for ParseError {}

fn err<T>(line: usize, message: impl Into<String>) -> Result<T, ParseError> {
    Err(ParseError { line, message: message.into() })
}

/// Strip a comment. `#` followed by a digit is a slot name, not a comment.
fn strip_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'#' && !bytes.get(i + 1).is_some_and(|b| b.is_ascii_digit()) {
            return &line[..i];
        }
        if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'/') {
            return &line[..i];
        }
        i += 1;
    }
    line
}

/// Split on commas that are not inside parentheses or quotes.
fn split_top_level(s: &str, sep: char) -> Vec<&str> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut quote = false;
    let mut start = 0;
    for (i, c) in s.char_indices() {
        match c {
            '"' => quote = !quote,
            '(' if !quote => depth += 1,
            ')' if !quote => depth -= 1,
            c if c == sep && depth == 0 && !quote => {
                out.push(&s[start..i]);
                start = i + c.len_utf8();
            }
            _ => {}
        }
    }
    out.push(&s[start..]);
    out
}

/// If `line` opens a section, return (target, rest of line).
fn section_header(line: &str, n: usize) -> Result<Option<(Target, String)>, ParseError> {
    if line.starts_with(char::is_whitespace) {
        return Ok(None);
    }
    let Some(colon) = line.find(':') else { return Ok(None) };
    let name = line[..colon].trim();
    let rest = line[colon + 1..].trim().to_string();
    let lower = name.to_ascii_lowercase();
    if lower == "when" || lower.starts_with("when ") || lower.starts_with("off when") {
        return Ok(None);
    }
    if name.eq_ignore_ascii_case("fallback") {
        return Ok(None);
    }
    let target = if name.eq_ignore_ascii_case("default") || name == "*" {
        Target::Default
    } else if let Some(slot) = name.strip_prefix('#') {
        match slot.trim().parse::<u8>() {
            Ok(s) if (1..=6).contains(&s) => Target::Slot(s),
            _ => return err(n, format!("`{name}` is not a party slot (#1 to #6)")),
        }
    } else {
        if name.is_empty() {
            return err(n, "a section needs a Pokémon name before the `:`");
        }
        Target::Species(name.to_string())
    };
    Ok(Some((target, rest)))
}

/// `lose when <condition>` (or `lost when`), if `body` is one.
fn loss_rule(body: &str, n: usize) -> Result<Option<LossRule>, ParseError> {
    let lower = body.to_ascii_lowercase();
    let Some(rest) = ["lose when", "lost when"].iter().find(|p| lower.starts_with(*p)).map(|p| body[p.len()..].trim()) else { return Ok(None) };
    if rest.is_empty() {
        return err(n, "write `lose when <condition>`");
    }
    Ok(Some(LossRule { cond: parse_expr(rest, n)?, line: n }))
}

/// `when <condition>: Move` (or `off when ...`, kept but turned off), if `body` is one.
fn interrupt(body: &str, n: usize) -> Result<Option<Interrupt>, ParseError> {
    let (body, off) = match body.get(..4) {
        Some(p) if p.eq_ignore_ascii_case("off ") => (body[4..].trim_start(), true),
        _ => (body, false),
    };
    let lower = body.to_ascii_lowercase();
    if !(lower.starts_with("when ") || lower.starts_with("when(")) {
        if off {
            return err(n, "only an interrupt can be turned off: `off when <condition>: Move`");
        }
        return Ok(None);
    }
    let parts = split_top_level(&body[4..], ':');
    if parts.len() != 2 {
        return err(n, "an interrupt looks like `when <condition>: Move`");
    }
    let cond = parse_expr(parts[0].trim(), n)?;
    let action = parts[1].trim();
    if action.is_empty() || action.contains(',') {
        return err(n, "an interrupt uses exactly one move");
    }
    Ok(Some(Interrupt { cond, action: MoveRef::action(action), off, line: n }))
}

/// `learn Move over Move`, `learn Move in slot N` or `don't learn Move`, if `body` is one.
fn learn_rule(body: &str, n: usize) -> Result<Option<LearnRule>, ParseError> {
    let lower = body.to_ascii_lowercase();
    if let Some(p) = ["don't learn ", "dont learn ", "don’t learn ", "skip "].iter().find(|p| lower.starts_with(*p)) {
        let mv = body[p.len()..].trim();
        if mv.is_empty() {
            return err(n, "write `don't learn Move`");
        }
        return Ok(Some(LearnRule { mv: MoveRef::new(mv), slot: LearnSlot::Skip, line: n }));
    }
    let Some(rest) = lower.strip_prefix("learn ").map(|_| body[6..].trim()) else { return Ok(None) };
    let rest_lower = rest.to_ascii_lowercase();
    let usage = "write `learn Move over Move`, `learn Move in slot N` or `don't learn Move`";
    if let Some(pos) = find_word(&rest_lower, "over") {
        let (mv, old) = (rest[..pos].trim(), rest[pos + 4..].trim());
        if mv.is_empty() || old.is_empty() {
            return err(n, usage);
        }
        return Ok(Some(LearnRule { mv: MoveRef::new(mv), slot: LearnSlot::Over(MoveRef::new(old)), line: n }));
    }
    if let Some(pos) = find_word(&rest_lower, "in slot").or_else(|| find_word(&rest_lower, "slot")) {
        let mv = rest[..pos].trim();
        let num = rest_lower[pos..].trim_start_matches("in slot").trim_start_matches("slot").trim();
        if mv.is_empty() {
            return err(n, usage);
        }
        return match num.parse::<u8>() {
            Ok(s) if (1..=4).contains(&s) => Ok(Some(LearnRule { mv: MoveRef::new(mv), slot: LearnSlot::Slot(s), line: n })),
            _ => err(n, format!("`{num}` is not a move slot (1 to 4)")),
        };
    }
    err(n, usage)
}

pub fn parse(text: &str) -> Result<Strategy, ParseError> {
    let mut sections: Vec<Section> = Vec::new();
    let mut lose: Vec<LossRule> = Vec::new();
    let mut interrupts: Vec<Interrupt> = Vec::new();
    let mut learn: Vec<LearnRule> = Vec::new();
    // Notepad and PowerShell save UTF-8 with a byte-order mark.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    for (i, raw) in text.lines().enumerate() {
        let n = i + 1;
        let line = strip_comment(raw);
        if line.trim().is_empty() {
            continue;
        }
        let body = if let Some((target, rest)) = section_header(line, n)? {
            if sections.iter().any(|s| s.target == target) {
                return err(n, format!("`{target}` has two sections"));
            }
            sections.push(Section { target, interrupts: vec![], steps: vec![], fallback: None, lose: vec![], line: n });
            rest
        } else {
            line.trim().to_string()
        };
        if body.is_empty() {
            continue;
        }
        if sections.is_empty() {
            if let Some(rule) = loss_rule(&body, n)? {
                lose.push(rule);
                continue;
            }
            if let Some(int) = interrupt(&body, n)? {
                interrupts.push(int);
                continue;
            }
        }
        if let Some(rule) = learn_rule(&body, n)? {
            if !sections.is_empty() {
                return err(n, "learning a move is for the whole battle: put the `learn` line before the first section");
            }
            if learn.iter().any(|r| r.mv.name.eq_ignore_ascii_case(&rule.mv.name)) {
                return err(n, format!("{} has two `learn` lines", rule.mv.name));
            }
            learn.push(rule);
            continue;
        }
        let Some(section) = sections.last_mut() else {
            return err(n, "steps before any section; start with e.g. `Pikachu: Return`");
        };
        parse_body(section, &body, n)?;
    }
    if sections.is_empty() {
        return err(1, "the strategy has no sections");
    }
    for s in &sections {
        if s.steps.is_empty() {
            return err(s.line, format!("`{}` has no steps (it needs at least one move)", s.target));
        }
    }
    Ok(Strategy { sections, lose, interrupts, learn })
}

fn parse_body(section: &mut Section, body: &str, n: usize) -> Result<(), ParseError> {
    if let Some(rule) = loss_rule(body, n)? {
        section.lose.push(rule);
        return Ok(());
    }
    if let Some(int) = interrupt(body, n)? {
        section.interrupts.push(int);
        return Ok(());
    }
    let lower = body.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("fallback")
        && rest.trim_start().starts_with(':') {
            let mv = body[body.find(':').unwrap() + 1..].trim();
            if mv.is_empty() {
                return err(n, "`fallback:` needs a move");
            }
            section.fallback = Some(MoveRef::action(mv));
            return Ok(());
        }
    for part in split_top_level(body, ',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        section.steps.push(parse_step(part, n)?);
    }
    Ok(())
}

fn parse_step(text: &str, n: usize) -> Result<Step, ParseError> {
    // `<step> retrap`: use the move again whenever the enemy mon it held gets free.
    let (text, retrap) = match text.rsplit_once(char::is_whitespace) {
        Some((rest, last)) if last.eq_ignore_ascii_case("retrap") && !rest.trim().is_empty() => (rest.trim_end(), true),
        _ => (text, false),
    };
    let step = parse_repeat(text, n)?;
    if retrap && !step.alternate.is_empty() {
        return err(n, "`retrap` works on a step with one move");
    }
    Ok(Step { retrap, ..step })
}

/// A step's moves: `Move`, or `Move / Move / ...` used in turn.
fn step_moves(names: &str, repeat: Repeat, n: usize) -> Result<Step, ParseError> {
    let mut moves = Vec::new();
    for name in names.split('/') {
        let name = name.trim();
        if name.is_empty() {
            return err(n, "write `Move / Move` to use moves in turn");
        }
        moves.push(MoveRef::action(name));
    }
    let action = moves.remove(0);
    Ok(Step { action, alternate: moves, repeat, retrap: false, line: n })
}

fn parse_repeat(text: &str, n: usize) -> Result<Step, ParseError> {
    let lower = text.to_ascii_lowercase();
    // `Move until <cond>` / `Move until KO`
    if let Some(pos) = find_word(&lower, "until") {
        let name = text[..pos].trim();
        let cond = text[pos + 5..].trim();
        if name.is_empty() || cond.is_empty() {
            return err(n, "write `Move until <condition>`");
        }
        let repeat = if cond.eq_ignore_ascii_case("ko") || cond.eq_ignore_ascii_case("ko'd") {
            Repeat::UntilKo
        } else {
            Repeat::Until(parse_expr(cond, n)?)
        };
        return step_moves(name, repeat, n);
    }
    // `Move to +N` / `Move to atk +N` / `Move to foe.acc -N`
    if let Some(pos) = find_word(&lower, "to") {
        let name = text[..pos].trim();
        let target: Vec<&str> = lower[pos + 2..].split_whitespace().collect();
        let (who, stat, num) = match target.as_slice() {
            // Without a stat: the one of mine the move raises, or the enemy's it lowers.
            [num] => (if num.starts_with('-') { Who::Foe } else { Who::Me }, None, *num),
            [stat, num] => {
                let (who, name) = match stat.split_once('.') {
                    Some(("my", s)) => (Who::Me, s),
                    Some(("foe", s)) => (Who::Foe, s),
                    _ => (Who::Me, *stat),
                };
                match Stat::parse(name) {
                    Some(s) => (who, Some(s), *num),
                    None => return err(n, format!("`{stat}` is not a stat (atk, def, spe, spa, spd, acc, eva; `foe.acc` for the enemy's)")),
                }
            }
            _ => return err(n, "write `Move to +N`, `Move to atk +N` or `Move to foe.acc -N`"),
        };
        let Some(stage) = parse_stage(num) else { return err(n, format!("`{num}` is not a stat stage (-6 to +6)")) };
        if name.is_empty() {
            return err(n, "write `Move to +N`");
        }
        return step_moves(name, Repeat::ToStage(who, stat, stage), n);
    }
    // `Move xN`
    let words: Vec<&str> = text.split_whitespace().collect();
    if let Some(last) = words.last() {
        let l = last.to_ascii_lowercase();
        if let Some(count) = l.strip_prefix('x').or_else(|| l.strip_prefix('×'))
            && let Ok(times) = count.parse::<u32>() {
                if words.len() < 2 {
                    return err(n, "write `Move xN`");
                }
                if times == 0 {
                    return err(n, "`x0` would never use the move");
                }
                let name = words[..words.len() - 1].join(" ");
                return step_moves(&name, Repeat::Times(times), n);
            }
    }
    step_moves(text, Repeat::Once, n)
}

fn parse_stage(s: &str) -> Option<i8> {
    let v: i8 = s.trim_start_matches('+').parse().ok()?;
    (-6..=6).contains(&v).then_some(v)
}

/// Byte position of `word` as a whole word in `s` (lowercase), outside parentheses.
fn find_word(s: &str, word: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut depth = 0i32;
    for (i, c) in s.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        if depth == 0 && s[i..].starts_with(word) {
            let before = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
            let after = bytes.get(i + word.len()).is_none_or(|b| !b.is_ascii_alphanumeric() && *b != b'_');
            if before && after && i > 0 {
                return Some(i);
            }
        }
    }
    None
}

// ---------------------------------------------------------------------------------------------
// Conditions

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Word(String),
    Num(i64),
    Signed(i64),
    Percent,
    LParen,
    RParen,
    Comma,
    Dot,
    Op(CmpOp),
    Str(String),
}

fn tokenize(s: &str, n: usize) -> Result<Vec<Tok>, ParseError> {
    let mut out = Vec::new();
    let cs: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        match c {
            '(' => out.push(Tok::LParen),
            ')' => out.push(Tok::RParen),
            ',' => out.push(Tok::Comma),
            '.' => out.push(Tok::Dot),
            '%' => out.push(Tok::Percent),
            // `#3`: an enemy party slot.
            '#' if cs.get(i + 1).is_some_and(|d| d.is_ascii_digit()) => {
                let mut j = i + 1;
                while j < cs.len() && cs[j].is_ascii_digit() {
                    j += 1;
                }
                out.push(Tok::Word(cs[i..j].iter().collect()));
                i = j;
                continue;
            }
            '"' | '\'' => {
                let end = cs[i + 1..].iter().position(|&d| d == c).map(|p| p + i + 1);
                let Some(end) = end else { return err(n, "unclosed quote") };
                out.push(Tok::Str(cs[i + 1..end].iter().collect()));
                i = end;
            }
            '<' | '>' | '=' | '!' => {
                let next = cs.get(i + 1).copied();
                let (op, len) = match (c, next) {
                    ('<', Some('=')) => (CmpOp::Le, 2),
                    ('>', Some('=')) => (CmpOp::Ge, 2),
                    ('=', Some('=')) => (CmpOp::Eq, 2),
                    ('!', Some('=')) => (CmpOp::Ne, 2),
                    ('<', _) => (CmpOp::Lt, 1),
                    ('>', _) => (CmpOp::Gt, 1),
                    ('=', _) => (CmpOp::Eq, 1),
                    _ => return err(n, "`!` on its own; use `not`"),
                };
                out.push(Tok::Op(op));
                i += len;
                continue;
            }
            '+' | '-' if cs.get(i + 1).is_some_and(|d| d.is_ascii_digit()) => {
                let start = i + 1;
                let mut j = start;
                while j < cs.len() && cs[j].is_ascii_digit() {
                    j += 1;
                }
                let v: i64 = cs[start..j].iter().collect::<String>().parse().unwrap();
                out.push(Tok::Signed(if c == '-' { -v } else { v }));
                i = j;
                continue;
            }
            c if c.is_ascii_digit() => {
                let mut j = i;
                while j < cs.len() && cs[j].is_ascii_digit() {
                    j += 1;
                }
                out.push(Tok::Num(cs[i..j].iter().collect::<String>().parse().unwrap()));
                i = j;
                continue;
            }
            c if c.is_alphanumeric() || c == '_' || c == '\'' || c == '-' || c == 'é' => {
                let mut j = i;
                while j < cs.len() && (cs[j].is_alphanumeric() || cs[j] == '_' || cs[j] == '\'' || cs[j] == '-') {
                    j += 1;
                }
                out.push(Tok::Word(cs[i..j].iter().collect()));
                i = j;
                continue;
            }
            _ => return err(n, format!("unexpected `{c}` in condition")),
        }
        i += 1;
    }
    Ok(out)
}

struct P<'a> {
    toks: &'a [Tok],
    pos: usize,
    line: usize,
    src: &'a str,
}

pub fn parse_expr(src: &str, line: usize) -> Result<Expr, ParseError> {
    let toks = tokenize(src, line)?;
    let mut p = P { toks: &toks, pos: 0, line, src };
    let e = p.or()?;
    if p.pos != toks.len() {
        return err(line, format!("could not understand the end of `{src}`"));
    }
    Ok(e)
}

impl P<'_> {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.pos).cloned();
        self.pos += 1;
        t
    }

    fn is_word(&self, w: &str) -> bool {
        matches!(self.peek(), Some(Tok::Word(x)) if x.eq_ignore_ascii_case(w))
    }

    fn fail<T>(&self, msg: impl Into<String>) -> Result<T, ParseError> {
        err(self.line, format!("{} (in `{}`)", msg.into(), self.src))
    }

    fn or(&mut self) -> Result<Expr, ParseError> {
        let mut e = self.and()?;
        while self.is_word("or") {
            self.pos += 1;
            e = Expr::Or(Box::new(e), Box::new(self.and()?));
        }
        Ok(e)
    }

    fn and(&mut self) -> Result<Expr, ParseError> {
        let mut e = self.not()?;
        while self.is_word("and") {
            self.pos += 1;
            e = Expr::And(Box::new(e), Box::new(self.not()?));
        }
        Ok(e)
    }

    fn not(&mut self) -> Result<Expr, ParseError> {
        if self.is_word("not") {
            self.pos += 1;
            return Ok(Expr::Not(Box::new(self.not()?)));
        }
        self.cmp()
    }

    fn cmp(&mut self) -> Result<Expr, ParseError> {
        if matches!(self.peek(), Some(Tok::LParen)) {
            self.pos += 1;
            let e = self.or()?;
            if self.next() != Some(Tok::RParen) {
                return self.fail("missing `)`");
            }
            return Ok(e);
        }
        let left = self.term()?;
        if let Some(Tok::Op(op)) = self.peek().cloned() {
            self.pos += 1;
            return self.comparison(left, op);
        }
        match left {
            Term::Bool(e) => Ok(e),
            Term::Quantity(_) => self.fail("a number on its own is not a condition; compare it, e.g. `my.hp% < 50`"),
            Term::Word(w) => self.fail(format!("`{w}` is not a condition")),
            Term::Status(_) | Term::Weather(_) => self.fail("compare it, e.g. `my.status == par`"),
            Term::LastMove(_) => self.fail("compare it, e.g. `foe.last_move == Charm`"),
        }
    }

    fn comparison(&mut self, left: Term, op: CmpOp) -> Result<Expr, ParseError> {
        let right = self.term()?;
        let eq = |e: Expr| -> Result<Expr, ParseError> {
            match op {
                CmpOp::Eq => Ok(e),
                CmpOp::Ne => Ok(Expr::Not(Box::new(e))),
                _ => err(self.line, format!("only `==` and `!=` work here (in `{}`)", self.src)),
            }
        };
        match (left, right) {
            (Term::Quantity(a), Term::Quantity(b)) => Ok(Expr::Cmp(a, op, b)),
            (Term::Status(who), Term::Word(w)) | (Term::Word(w), Term::Status(who)) => match StatusKind::parse(&w.to_ascii_lowercase()) {
                Some(s) => eq(Expr::StatusIs(who, s)),
                None => self.fail(format!("`{w}` is not a status (par, slp, psn, brn, frz, any, none)")),
            },
            (Term::Weather(()), Term::Word(w)) | (Term::Word(w), Term::Weather(())) => match WeatherKind::parse(&w.to_ascii_lowercase()) {
                Some(k) => eq(Expr::WeatherIs(k)),
                None => self.fail(format!("`{w}` is not a weather (rain, sun, sand, none)")),
            },
            (Term::LastMove(who), Term::Word(w)) | (Term::Word(w), Term::LastMove(who)) => eq(Expr::LastMoveIs(who, MoveRef::new(&w))),
            (Term::Status(who), Term::Bool(Expr::StatusIs(_, s))) => eq(Expr::StatusIs(who, s)),
            _ => self.fail("these two sides cannot be compared"),
        }
    }

    /// A move name inside parentheses: the raw words up to `,` or `)`.
    fn move_arg(&mut self) -> Result<String, ParseError> {
        let mut words = Vec::new();
        while let Some(t) = self.peek() {
            match t {
                Tok::Word(w) | Tok::Str(w) => words.push(w.clone()),
                Tok::Num(v) => words.push(v.to_string()),
                Tok::Signed(v) => words.push(format!("{v:+}")),
                Tok::Dot => words.push(".".into()),
                _ => break,
            }
            self.pos += 1;
        }
        if words.is_empty() {
            return self.fail("expected a move name");
        }
        Ok(words.join(" ").replace(" . ", ".").replace(" .", "."))
    }

    /// `(Pidgeot)` / `(#3)`: one enemy mon, by species or party slot.
    fn foe_arg(&mut self, what: &str) -> Result<Target, ParseError> {
        let args = self.call_args()?;
        if args.len() != 1 {
            return self.fail(format!("`{what}` takes one Pokémon: a species, or a party slot like #3"));
        }
        let a = args[0].trim();
        if let Some(n) = a.strip_prefix('#') {
            return match n.trim().parse::<u8>() {
                Ok(s) if (1..=6).contains(&s) => Ok(Target::Slot(s)),
                _ => self.fail(format!("`{a}` is not a party slot (#1 to #6)")),
            };
        }
        if a.eq_ignore_ascii_case("default") || a.eq_ignore_ascii_case("any") {
            return self.fail(format!("`{what}` needs a Pokémon: a species, or a party slot like #3"));
        }
        Ok(Target::Species(a.to_string()))
    }

    fn call_args(&mut self) -> Result<Vec<String>, ParseError> {
        if self.next() != Some(Tok::LParen) {
            return self.fail("expected `(`");
        }
        let mut args = vec![self.move_arg()?];
        loop {
            // `50%`: a percentage argument.
            if matches!(self.peek(), Some(Tok::Percent)) {
                self.pos += 1;
                args.last_mut().unwrap().push('%');
            }
            match self.next() {
                Some(Tok::Comma) => args.push(self.move_arg()?),
                Some(Tok::RParen) => break,
                _ => return self.fail("expected `,` or `)`"),
            }
        }
        Ok(args)
    }

    fn term(&mut self) -> Result<Term, ParseError> {
        match self.next() {
            Some(Tok::Num(v)) => {
                if matches!(self.peek(), Some(Tok::Percent)) {
                    self.pos += 1;
                }
                Ok(Term::Quantity(Quantity::Literal(v)))
            }
            Some(Tok::Signed(v)) => Ok(Term::Quantity(Quantity::Literal(v))),
            Some(Tok::Str(s)) => Ok(Term::Word(s)),
            Some(Tok::Word(w)) => self.word(w),
            _ => self.fail("expected a condition"),
        }
    }

    fn word(&mut self, w: String) -> Result<Term, ParseError> {
        let lw = w.to_ascii_lowercase();
        // my.x / foe.x
        if (lw == "my" || lw == "foe" || lw == "me" || lw == "enemy") && matches!(self.peek(), Some(Tok::Dot)) {
            self.pos += 1;
            let who = if lw == "my" || lw == "me" { Who::Me } else { Who::Foe };
            let Some(Tok::Word(field)) = self.next() else { return self.fail("expected a field after `.`") };
            return self.field(who, &field.to_ascii_lowercase());
        }
        match lw.as_str() {
            "true" => return Ok(Term::Bool(Expr::Const(true))),
            "false" => return Ok(Term::Bool(Expr::Const(false))),
            "turn" => return Ok(Term::Quantity(Quantity::Turn)),
            "turns_here" => return Ok(Term::Quantity(Quantity::TurnsHere)),
            "foes_left" => return Ok(Term::Quantity(Quantity::FoesLeft)),
            "weather" => return Ok(Term::Weather(())),
            "weather_turns" => return Ok(Term::Quantity(Quantity::WeatherTurns)),
            "outspeeds" | "outspeed" => return Ok(Term::Bool(Expr::Outspeeds(Who::Me))),
            "knows" | "mimicked" => return self.field(Who::Me, &lw),
            "alive" | "fainted" => {
                let target = self.foe_arg(&lw)?;
                let alive = Expr::FoeAlive(target);
                return Ok(Term::Bool(if lw == "alive" { alive } else { Expr::Not(Box::new(alive)) }));
            }
            "in_ko_range" | "can_ko" | "always_kos" => {
                let args = self.call_args()?;
                let (mut crit, mut chance) = (false, None);
                for a in &args[1..] {
                    let a = a.to_ascii_lowercase();
                    if a == "crit" {
                        crit = true;
                    } else if a == "nocrit" || a == "no_crit" {
                        crit = false;
                    } else if lw == "can_ko"
                        && let Some(n) = a.strip_suffix('%').and_then(|n| n.trim().parse::<u8>().ok())
                        && n <= 100
                        && chance.is_none()
                    {
                        chance = Some(n);
                    } else if lw == "can_ko" {
                        return self.fail(format!("`{a}`: after the move, `can_ko` takes only `crit` and a chance like `50%`"));
                    } else {
                        return self.fail(format!("`{a}`: the second argument can only be `crit`"));
                    }
                }
                if args.len() > 3 || (lw != "can_ko" && args.len() > 2) {
                    return self.fail("too many arguments");
                }
                if lw == "in_ko_range" {
                    let mv = if args[0].eq_ignore_ascii_case("any") { None } else { Some(MoveRef::new(&args[0])) };
                    return Ok(Term::Bool(Expr::InKoRange { mv, crit }));
                }
                if args[0].eq_ignore_ascii_case("any") {
                    return self.fail(format!("`{lw}` needs a move of yours"));
                }
                let chance = if lw == "always_kos" { 100 } else { chance.unwrap_or(0) };
                return Ok(Term::Bool(Expr::CanKo { mv: MoveRef::new(&args[0]), crit, chance }));
            }
            _ => {}
        }
        // Shorthand for my status: `paralyzed`, `asleep`, ...
        if let Some(s) = StatusKind::parse(&lw)
            && (lw.ends_with("ed") || lw == "asleep" || lw == "frozen") {
                return Ok(Term::Bool(Expr::StatusIs(Who::Me, s)));
            }
        Ok(Term::Word(w))
    }

    fn field(&mut self, who: Who, f: &str) -> Result<Term, ParseError> {
        let percent = matches!(self.peek(), Some(Tok::Percent));
        Ok(match f {
            "hp" if percent => {
                self.pos += 1;
                Term::Quantity(Quantity::HpPercent(who))
            }
            "hp" => Term::Quantity(Quantity::Hp(who)),
            "max_hp" | "maxhp" => Term::Quantity(Quantity::MaxHp(who)),
            "level" | "lv" => Term::Quantity(Quantity::Level(who)),
            "status" => Term::Status(who),
            "last_move" => Term::LastMove(who),
            "outspeeds" | "outspeed" => Term::Bool(Expr::Outspeeds(who)),
            "is" if who == Who::Foe => Term::Bool(Expr::FoeIs(self.foe_arg("foe.is")?)),
            "just_in" | "just_sent_out" | "new" if who == Who::Foe => Term::Bool(Expr::FoeJustIn),
            "pp" => {
                let args = self.call_args()?;
                if args.len() != 1 {
                    return self.fail("`pp(Move)` takes one move");
                }
                let m = MoveRef::new(&args[0]);
                Term::Quantity(if who == Who::Me { Quantity::Pp(m) } else { Quantity::FoePp(m) })
            }
            "knows" | "has" if who == Who::Me => {
                let args = self.call_args()?;
                if args.len() != 1 {
                    return self.fail("`knows(Move)` takes one move");
                }
                Term::Bool(Expr::Knows(MoveRef::new(&args[0])))
            }
            // `mimicked` / `mimicked(Leer)`.
            "mimicked" if who == Who::Me => {
                if !matches!(self.peek(), Some(Tok::LParen)) {
                    Term::Bool(Expr::Mimicked(None))
                } else {
                    let args = self.call_args()?;
                    if args.len() != 1 {
                        return self.fail("`mimicked(Move)` takes one move");
                    }
                    Term::Bool(Expr::Mimicked(Some(MoveRef::new(&args[0]))))
                }
            }
            "used" => {
                let args = self.call_args()?;
                if args.len() != 1 {
                    return self.fail("`used(Move)` takes one move");
                }
                Term::Bool(Expr::Used(who, MoveRef::new(&args[0])))
            }
            _ => {
                if let Some(stat) = Stat::parse(f) {
                    Term::Quantity(Quantity::Stage(who, stat))
                } else if let Some(flag) = Flag::parse(f) {
                    Term::Bool(Expr::Flag(who, flag))
                } else if let Some(s) = StatusKind::parse(f) {
                    Term::Bool(Expr::StatusIs(who, s))
                } else {
                    return self.fail(format!("`{}` has no field `{f}`", if who == Who::Me { "my" } else { "foe" }));
                }
            }
        })
    }
}

enum Term {
    Quantity(Quantity),
    Bool(Expr),
    Status(Who),
    Weather(()),
    LastMove(Who),
    Word(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    const JIGGLYPUFF: &str = "# Jigglypuff vs Red
Pikachu:   Return
Espeon:    Attract, Return
Snorlax:
  when in_ko_range(Body Slam): Rest
  Curse x6, Return
Venusaur:  Return
Charizard: Return
Blastoise: Return
";

    const NIDORINA: &str = "# Nidorina vs Red
Pikachu:
  when in_ko_range(Thunder): Rest
  when my.atk < +2 and foe.used(Charm): Curse
  Attract, Curse to +2, Return
Espeon:    Return
Snorlax:
  when paralyzed or in_ko_range(Body Slam): Rest
  Curse to +6
  Curse until not foe.reflect
  Return
Venusaur:  Return
Charizard: Return
Blastoise: Return
";

    #[test]
    fn jigglypuff_example() {
        let s = parse(JIGGLYPUFF).unwrap();
        assert_eq!(s.sections.len(), 6);
        let snorlax = &s.sections[2];
        assert_eq!(snorlax.target, Target::Species("Snorlax".into()));
        assert_eq!(snorlax.interrupts.len(), 1);
        assert_eq!(snorlax.interrupts[0].cond, Expr::InKoRange { mv: Some(MoveRef::new("Body Slam")), crit: false });
        assert_eq!(snorlax.interrupts[0].action.name, "Rest");
        assert_eq!(snorlax.steps.len(), 2);
        assert_eq!(snorlax.steps[0].repeat, Repeat::Times(6));
        assert_eq!(snorlax.steps[0].action.name, "Curse");
        assert_eq!(snorlax.steps[1].repeat, Repeat::Once);
        assert_eq!(s.sections[1].steps.iter().map(|s| s.action.name.as_str()).collect::<Vec<_>>(), ["Attract", "Return"]);
    }

    #[test]
    fn interrupts_after_the_steps() {
        let before = parse("Snorlax:\n  when in_ko_range(Body Slam): Rest\n  Curse x6, Return\n").unwrap();
        let after = parse("Snorlax:\n  Curse x6, Return\n  when in_ko_range(Body Slam): Rest\n").unwrap();
        let shape = |s: &Strategy| (s.sections[0].steps.iter().map(|x| x.to_string()).collect::<Vec<_>>(), s.sections[0].interrupts.iter().map(|i| i.cond.clone()).collect::<Vec<_>>());
        assert_eq!(shape(&before), shape(&after));
        // Printed with the steps first.
        assert_eq!(before.to_string(), "Snorlax:\n  Curse x6, Return\n  when in_ko_range(Body Slam): Rest\n");
    }

    #[test]
    fn retrap_steps() {
        let s = parse("Onix:
  Wrap retrap, Fire Spin x2 RETRAP
  Clamp until foe.toxic retrap
  Return
").unwrap();
        let steps = &s.sections[0].steps;
        assert_eq!(steps.iter().map(|s| (s.action.name.as_str(), s.retrap)).collect::<Vec<_>>(), [("Wrap", true), ("Fire Spin", true), ("Clamp", true), ("Return", false)]);
        assert_eq!(steps[1].repeat, Repeat::Times(2));
        assert_eq!(steps[2].repeat, Repeat::Until(Expr::Flag(Who::Foe, Flag::Toxic)));
        assert_eq!(parse_expr("not foe.bound", 1).unwrap(), Expr::Not(Box::new(Expr::Flag(Who::Foe, Flag::Bound))));
    }

    #[test]
    fn moves_in_turn() {
        let s = parse("Venusaur:\n  Curse/Protect until weather == none, Swords Dance / Protect to +6\n  Return\n").unwrap();
        let steps = &s.sections[0].steps;
        let names = |st: &Step| st.moves().map(|m| m.name.clone()).collect::<Vec<_>>();
        assert_eq!(names(&steps[0]), ["Curse", "Protect"]);
        assert_eq!(steps[0].repeat, Repeat::Until(Expr::WeatherIs(WeatherKind::None)));
        assert_eq!(names(&steps[1]), ["Swords Dance", "Protect"]);
        assert_eq!(steps[1].repeat, Repeat::ToStage(Who::Me, None, 6));
        assert!(steps[2].alternate.is_empty());
        assert!(parse("Onix: Wrap / Protect retrap").is_err());
        assert!(parse("Onix: Curse / x2").is_err());
    }

    #[test]
    fn byte_order_mark_is_ignored() {
        let s = parse("\u{feff}# saved by Notepad\nPikachu: Return\n").unwrap();
        assert_eq!(s.sections.len(), 1);
    }

    #[test]
    fn nidorina_example() {
        let s = parse(NIDORINA).unwrap();
        let pika = &s.sections[0];
        assert_eq!(pika.interrupts.len(), 2);
        assert_eq!(
            pika.interrupts[1].cond,
            Expr::And(
                Box::new(Expr::Cmp(Quantity::Stage(Who::Me, Stat::Atk), CmpOp::Lt, Quantity::Literal(2))),
                Box::new(Expr::Used(Who::Foe, MoveRef::new("Charm")))
            )
        );
        assert_eq!(pika.steps[1].repeat, Repeat::ToStage(Who::Me, None, 2));
        let snorlax = &s.sections[2];
        assert_eq!(
            snorlax.interrupts[0].cond,
            Expr::Or(
                Box::new(Expr::StatusIs(Who::Me, StatusKind::Par)),
                Box::new(Expr::InKoRange { mv: Some(MoveRef::new("Body Slam")), crit: false })
            )
        );
        assert_eq!(snorlax.steps[1].repeat, Repeat::Until(Expr::Not(Box::new(Expr::Flag(Who::Foe, Flag::Reflect)))));
        assert_eq!(snorlax.steps[2].repeat, Repeat::Once);
    }

    #[test]
    fn nidorino_example_and_misc() {
        let s = parse("Venusaur:  Return, Rain Dance, Return, Return\nCharizard: Thunder until KO\n#3: Thunder\ndefault: Return\n").unwrap();
        assert_eq!(s.sections[0].steps.len(), 4);
        assert_eq!(s.sections[0].steps[1].action.name, "Rain Dance");
        assert_eq!(s.sections[1].steps[0].repeat, Repeat::UntilKo);
        assert_eq!(s.sections[2].target, Target::Slot(3));
        assert_eq!(s.sections[3].target, Target::Default);
    }

    #[test]
    fn conditions() {
        let e = parse_expr("my.hp% < 50 and (foe.status == slp or weather == rain)", 1).unwrap();
        assert!(matches!(e, Expr::And(..)));
        assert_eq!(parse_expr("in_ko_range(any, crit)", 1).unwrap(), Expr::InKoRange { mv: None, crit: true });
        assert_eq!(
            parse_expr("my.pp(Body Slam) > 0", 1).unwrap(),
            Expr::Cmp(Quantity::Pp(MoveRef::new("Body Slam")), CmpOp::Gt, Quantity::Literal(0))
        );
        assert_eq!(
            parse_expr("foe.pp(Sunny Day) == 0", 1).unwrap(),
            Expr::Cmp(Quantity::FoePp(MoveRef::new("Sunny Day")), CmpOp::Eq, Quantity::Literal(0))
        );
        assert_eq!(
            parse_expr("weather == sun and weather_turns == 1", 1).unwrap(),
            Expr::And(
                Box::new(Expr::WeatherIs(WeatherKind::Sun)),
                Box::new(Expr::Cmp(Quantity::WeatherTurns, CmpOp::Eq, Quantity::Literal(1)))
            )
        );
        assert_eq!(parse_expr("foe.last_move == Charm", 1).unwrap(), Expr::LastMoveIs(Who::Foe, MoveRef::new("Charm")));
        assert_eq!(
            parse_expr("foe.last_move != \"Body Slam\"", 1).unwrap(),
            Expr::Not(Box::new(Expr::LastMoveIs(Who::Foe, MoveRef::new("Body Slam"))))
        );
        assert_eq!(parse_expr("not foe.light_screen", 1).unwrap(), Expr::Not(Box::new(Expr::Flag(Who::Foe, Flag::LightScreen))));
        assert_eq!(
            parse_expr("can_ko(Return)", 1).unwrap(),
            Expr::CanKo { mv: MoveRef::new("Return"), crit: false, chance: 0 }
        );
        assert_eq!(
            parse_expr("can_ko(Return, 50%)", 1).unwrap(),
            Expr::CanKo { mv: MoveRef::new("Return"), crit: false, chance: 50 }
        );
        assert_eq!(
            parse_expr("can_ko(\"Body Slam\", crit, 75 %)", 1).unwrap(),
            Expr::CanKo { mv: MoveRef::new("Body Slam"), crit: true, chance: 75 }
        );
        assert_eq!(parse_expr("outspeeds", 1).unwrap(), Expr::Outspeeds(Who::Me));
        let pidgeot = || Target::Species("Pidgeot".into());
        assert_eq!(parse_expr("foe.is(Pidgeot)", 1).unwrap(), Expr::FoeIs(pidgeot()));
        assert_eq!(parse_expr("foe.is(#3)", 1).unwrap(), Expr::FoeIs(Target::Slot(3)));
        assert_eq!(parse_expr("alive(Pidgeot)", 1).unwrap(), Expr::FoeAlive(pidgeot()));
        assert_eq!(parse_expr("fainted(#2)", 1).unwrap(), Expr::Not(Box::new(Expr::FoeAlive(Target::Slot(2)))));
        assert_eq!(parse_expr("enemy.just_sent_out", 1).unwrap(), Expr::FoeJustIn);
        assert_eq!(parse_expr("mimicked", 1).unwrap(), Expr::Mimicked(None));
        assert_eq!(parse_expr("my.mimicked(Leer)", 1).unwrap(), Expr::Mimicked(Some(MoveRef::new("Leer"))));
        assert_eq!(parse_expr("knows(Leer)", 1).unwrap(), Expr::Knows(MoveRef::new("Leer")));
        for text in ["mimicked", "mimicked(Leer)", "knows(Thunder Wave)", "not mimicked and my.last_move == Mimic"] {
            assert_eq!(parse_expr(text, 1).unwrap().to_string(), text);
        }
        assert!(parse_expr("my.is(Pidgeot)", 1).is_err() && parse_expr("alive(#7)", 1).is_err() && parse_expr("alive(default)", 1).is_err());
        // Printed back the same way.
        for t in ["foe.is(Pidgeot)", "alive(#3)", "not alive(\"Mr. Mime\")", "foe.just_in and foes_left > 1"] {
            assert_eq!(parse_expr(t, 1).unwrap().to_string(), t);
        }
        assert_eq!(parse_expr("my.outspeed", 1).unwrap(), Expr::Outspeeds(Who::Me));
        assert_eq!(parse_expr("not foe.outspeeds", 1).unwrap(), Expr::Not(Box::new(Expr::Outspeeds(Who::Foe))));
        assert_eq!(parse_expr("always_kos(Return)", 1).unwrap(), Expr::CanKo { mv: MoveRef::new("Return"), crit: false, chance: 100 });
        assert!(parse_expr("can_ko(Return, 150%)", 1).is_err());
        assert!(parse_expr("always_kos(Return, 50%)", 1).is_err());
        assert!(parse_expr("in_ko_range(any, 50%)", 1).is_err());
        assert!(parse_expr("my.hp% <", 1).is_err());
        assert!(parse_expr("foe.bogus", 1).is_err());
    }

    #[test]
    fn mimic_names_the_move_to_copy() {
        let s = parse("Spearow:
  Mimic(Leer) x2, Mimic(\"Body Slam\") until KO
  when foe.used(Peck): Mimic( Peck )
").unwrap();
        let sec = &s.sections[0];
        let copied = |m: &MoveRef| (m.name.clone(), m.copies.as_ref().map(|c| c.name.clone()));
        assert_eq!(copied(&sec.steps[0].action), ("Mimic".into(), Some("Leer".into())));
        assert_eq!(sec.steps[0].repeat, Repeat::Times(2));
        assert_eq!(copied(&sec.steps[1].action), ("Mimic".into(), Some("Body Slam".into())));
        assert_eq!(copied(&sec.interrupts[0].action), ("Mimic".into(), Some("Peck".into())));
        assert_eq!(copied(&parse("Spearow: Mimic").unwrap().sections[0].steps[0].action), ("Mimic".into(), None));
    }

    #[test]
    fn errors_have_lines() {
        let e = parse("Pikachu: Return\nEspeon:\n").unwrap_err();
        assert_eq!(e.line, 2);
        let e = parse("  Return\n").unwrap_err();
        assert_eq!(e.line, 1);
        let e = parse("Pikachu: Return\nPikachu: Return\n").unwrap_err();
        assert_eq!(e.line, 2);
        assert!(parse("Pikachu: Return x0").is_err());
        assert!(parse("Pikachu: Curse to +7").is_err());
    }

    #[test]
    fn stat_named_to() {
        let s = parse("Snorlax: Swords Dance to atk +6, Return").unwrap();
        assert_eq!(s.sections[0].steps[0].repeat, Repeat::ToStage(Who::Me, Some(Stat::Atk), 6));
        let repeat = |t: &str| parse(&format!("default: {t}")).map(|s| (s.sections[0].steps[0].repeat.clone(), s.sections[0].steps[0].to_string()));
        for (text, want, printed) in [
            ("Mud-Slap to foe.acc -6", Repeat::ToStage(Who::Foe, Some(Stat::Acc), -6), "Mud-Slap to foe.acc -6"),
            ("Mud-Slap to -6", Repeat::ToStage(Who::Foe, None, -6), "Mud-Slap to -6"),
            ("Curse to my.atk +2", Repeat::ToStage(Who::Me, Some(Stat::Atk), 2), "Curse to atk +2"),
            ("Curse to spe -1", Repeat::ToStage(Who::Me, Some(Stat::Spe), -1), "Curse to spe -1"),
        ] {
            assert_eq!(repeat(text).unwrap(), (want, printed.to_string()));
        }
        assert!(repeat("Mud-Slap to foe.hp -6").is_err());
        assert_eq!(s.sections[0].steps[0].action.name, "Swords Dance");
    }

    #[test]
    fn generation_4_flags_and_fog() {
        assert_eq!(parse_expr("foe.stealth_rock", 1).unwrap(), Expr::Flag(Who::Foe, Flag::StealthRock));
        assert_eq!(parse_expr("my.taunted", 1).unwrap(), Expr::Flag(Who::Me, Flag::Taunted));
        assert_eq!(parse_expr("weather == fog", 1).unwrap(), Expr::WeatherIs(WeatherKind::Fog));
        assert_eq!(parse_expr("foe.charging", 1).unwrap(), Expr::Flag(Who::Foe, Flag::Charging));
        assert_eq!(parse_expr("foe.invulnerable", 1).unwrap(), Expr::Flag(Who::Foe, Flag::SemiInvulnerable));
        // Every flag prints back to a name that parses to it.
        for f in Flag::ALL {
            assert_eq!(Flag::parse(f.name()), Some(f), "{f:?}");
        }
    }

    #[test]
    fn loss_rules() {
        let s = parse("lose when my.hp% < 50\nVenusaur:\n  Return\n  lose when foe.used(Sunny Day)\nlost when my.paralyzed\ndefault: Return\n").unwrap();
        assert_eq!(s.lose.len(), 1);
        assert_eq!(s.lose[0].cond, parse_expr("my.hp% < 50", 1).unwrap());
        // After a section, the rule is that section's.
        assert_eq!(s.sections[0].lose.iter().map(|r| r.cond.to_string()).collect::<Vec<_>>(), ["foe.used(Sunny Day)", "my.status == par"]);
        assert!(s.sections[1].lose.is_empty());
        assert!(parse("lose when\nPikachu: Return").is_err());
    }

    #[test]
    fn learn_rules() {
        let s = parse("learn Thunderbolt over Tail Whip\nLEARN Body Slam in slot 3\nlearn Agility slot 1\ndon't learn Light Screen\nskip Thunder\nPikachu: Thunderbolt\n").unwrap();
        let got: Vec<(String, LearnSlot)> = s.learn.iter().map(|r| (r.mv.name.clone(), r.slot.clone())).collect();
        assert_eq!(
            got,
            [
                ("Thunderbolt".into(), LearnSlot::Over(MoveRef::new("Tail Whip"))),
                ("Body Slam".into(), LearnSlot::Slot(3)),
                ("Agility".into(), LearnSlot::Slot(1)),
                ("Light Screen".into(), LearnSlot::Skip),
                ("Thunder".into(), LearnSlot::Skip),
            ]
        );
        assert_eq!(s.learn[1].line, 2);
        for bad in ["learn Thunderbolt in slot 5\nPikachu: Tackle", "learn Thunderbolt\nPikachu: Tackle", "learn over Tackle\nPikachu: Tackle", "learn Thunder over Tackle\nlearn thunder in slot 1\nPikachu: Tackle"] {
            assert!(parse(bad).is_err(), "{bad}");
        }
        // Only before the first section.
        let e = parse("Pikachu:\n  Tackle\n  learn Thunderbolt over Tackle\n").unwrap_err();
        assert_eq!(e.line, 3);
        let mut s = s;
        for (r, id) in s.learn.iter_mut().zip([10, 11, 12, 13, 14]) {
            r.mv.id = id;
        }
        if let LearnSlot::Over(m) = &mut s.learn[0].slot {
            m.id = 39;
        }
        assert_eq!(s.learn_slot(10, [33, 39, 0, 0]), Some(1));
        assert_eq!(s.learn_slot(10, [33, 45, 0, 0]), None, "the move to forget is gone");
        assert_eq!(s.learn_slot(11, [33, 45, 1, 2]), Some(2));
        assert_eq!(s.learn_slot(13, [33, 45, 1, 2]), None);
        assert_eq!(s.learn_slot(99, [33, 45, 1, 2]), None, "no rule: not learned");
    }

    #[test]
    fn any_status() {
        let e = parse_expr("my.status == any", 1).unwrap();
        assert_eq!(e, Expr::StatusIs(Who::Me, StatusKind::Any));
        assert_eq!(e.to_string(), "my.status == any");
        assert_eq!(parse_expr("statused", 1).unwrap(), e);
        assert_eq!(parse_expr("foe.status != any", 1).unwrap(), Expr::Not(Box::new(Expr::StatusIs(Who::Foe, StatusKind::Any))));
        for s in [StatusKind::Par, StatusKind::Slp, StatusKind::Psn, StatusKind::Brn, StatusKind::Frz] {
            assert!(StatusKind::Any.matches(s) && s.matches(s), "{s:?}");
        }
        assert!(!StatusKind::Any.matches(StatusKind::None));
        assert!(!StatusKind::Par.matches(StatusKind::Slp));
    }
}
