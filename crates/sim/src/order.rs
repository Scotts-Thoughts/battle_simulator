//! The order a trainer sends out its party, by each game's own rule, for a player Pokémon that
//! stays in all battle (the simulator's case). Slot 0 always leads. Generation 1 then goes down
//! the party; Crystal and Generation 3 pick by type matchups against the player, so the order is
//! fixed by the battle's start, except for a last group the game picks among at random
//! (Crystal) or by the battle's state (Generation 3). That group is listed in party order.
//!
//! An AI switch mid-battle (most Crystal and Generation 3 trainers may switch) or a Roar can
//! still bring a Pokémon in out of turn.

/// Chart entries (tenths) folded the way the games do: from 10, `v = v * t / 10` per entry.
pub fn fold(entries: impl IntoIterator<Item = u8>) -> u32 {
    entries.into_iter().fold(10u32, |v, t| v * t as u32 / 10)
}

/// Crystal, `FindMonInOTPartyToSwitchIntoBattle`: after the lead, Pokémon with a move that is
/// super effective on the player and that the player's types do not hit super effectively; then
/// the rest except those only weak to the player; each group in party order. The weak ones come
/// last, chosen at random. `enemy_se(i)`: slot i has a move super effective on the player;
/// `player_se(i)`: one of the player's types is super effective on slot i.
/// Returns the order and how many of its first entries are certain.
pub fn crystal(n: usize, enemy_se: impl Fn(usize) -> bool, player_se: impl Fn(usize) -> bool) -> (Vec<u8>, usize) {
    if n == 0 {
        return (vec![], 0);
    }
    let (mut good, mut neutral, mut bad) = (vec![], vec![], vec![]);
    for i in 1..n {
        match (enemy_se(i), player_se(i)) {
            (true, false) => good.push(i as u8),
            (false, true) => bad.push(i as u8),
            _ => neutral.push(i as u8),
        }
    }
    let fixed = if bad.len() > 1 { 1 + good.len() + neutral.len() } else { n };
    let order = std::iter::once(0).chain(good).chain(neutral).chain(bad).collect();
    (order, fixed)
}

/// Generation 3, `GetMostSuitableMonToSwitchInto`: after the lead, Pokémon with a super
/// effective move on the player, the one the player's types hit hardest first (`type_dmg`, the
/// game's own u8 product; 0 rules a Pokémon out), party order on ties. The rest are picked by a
/// damage estimate that depends on the battle so far.
pub fn gen3(n: usize, type_dmg: impl Fn(usize) -> u8, has_se: impl Fn(usize) -> bool) -> (Vec<u8>, usize) {
    if n == 0 {
        return (vec![], 0);
    }
    let mut qualified: Vec<(u8, u8)> = (1..n).filter(|&i| has_se(i)).map(|i| (type_dmg(i), i as u8)).filter(|&(d, _)| d > 0).collect();
    qualified.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let rest: Vec<u8> = (1..n as u8).filter(|i| !qualified.iter().any(|q| q.1 == *i)).collect();
    let fixed = if rest.len() > 1 { 1 + qualified.len() } else { n };
    let order = std::iter::once(0).chain(qualified.into_iter().map(|q| q.1)).chain(rest).collect();
    (order, fixed)
}

/// Generation 4, `BattleAI_PostKOSwitchIn`: the same two stages as Generation 3. First, of the
/// Pokémon with a super effective move on the player (any move, status moves included), the one
/// whose types score highest against the player's (`score`: the game's u8 sum of
/// `BattleSystem_TypeMatchupMultiplier` for each of its two types, which overflows past 255),
/// party order on ties; then a damage estimate that depends on the battle so far.
pub fn gen4(n: usize, score: impl Fn(usize) -> u8, has_se: impl Fn(usize) -> bool) -> (Vec<u8>, usize) {
    gen3(n, score, has_se)
}

/// Generation 3's u8 product of the player's types against a Pokémon: each of the player's two
/// type slots (the same type twice for a single-typed Pokémon) folded over its chart entries.
pub fn gen3_type_dmg(per_type_entries: [Vec<u8>; 2]) -> u8 {
    per_type_entries.iter().flatten().fold(10u8, |v, &t| (v as u16 * t as u16 / 10) as u8)
}

/// Generation 3 `TypeCalc`'s verdict over a move's chart entries: ×2 cancels a ×0.5 seen before
/// it and the other way round, and a ×0 rules the move out.
pub fn gen3_super_effective(entries: &[u8]) -> bool {
    let (mut se, mut nve) = (false, false);
    for &t in entries {
        match t {
            0 => return false,
            5 if se => se = false,
            5 => nve = true,
            20 if nve => nve = false,
            20 => se = true,
            _ => {}
        }
    }
    se
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crystal_order() {
        // Red against a Poison player: only Espeon (slot 1) has a super effective move.
        let (order, fixed) = crystal(6, |i| i == 1, |_| false);
        assert_eq!((order, fixed), (vec![0, 1, 2, 3, 4, 5], 6));
        // Good first, then neutral, then the weak ones (random among themselves).
        let (order, fixed) = crystal(6, |i| i == 4, |i| i == 1 || i == 2);
        assert_eq!((order, fixed), (vec![0, 4, 3, 5, 1, 2], 4));
        // A single weak one is not a choice.
        assert_eq!(crystal(3, |_| false, |i| i == 1), (vec![0, 2, 1], 3));
        assert_eq!(crystal(0, |_| true, |_| true), (vec![], 0));
    }

    #[test]
    fn gen3_order() {
        // Slots 2 and 3 qualify; 3 takes more from the player's types, so it comes first.
        let dmg = [10, 10, 20, 40, 10];
        let (order, fixed) = gen3(5, |i| dmg[i], |i| i == 2 || i == 3);
        assert_eq!((order, fixed), (vec![0, 3, 2, 1, 4], 3));
        // Immune to the player's types: not chosen in the first round.
        assert_eq!(gen3(3, |i| if i == 1 { 0 } else { 10 }, |_| true), (vec![0, 2, 1], 3));
    }

    #[test]
    fn folding() {
        assert_eq!(fold([20, 20]), 40);
        assert_eq!(fold([20, 5]), 10);
        assert_eq!(fold([]), 10);
        // Fire on Water/Rock, a single-typed player counted twice: 10 → 5 → 2 → 1 → 0.
        assert_eq!(gen3_type_dmg([vec![5, 5], vec![5, 5]]), 0);
        assert_eq!(gen3_type_dmg([vec![20, 20], vec![20, 20]]), 160);
        assert!(gen3_super_effective(&[20]));
        assert!(!gen3_super_effective(&[20, 5]));
        assert!(gen3_super_effective(&[20, 20]));
        assert!(!gen3_super_effective(&[20, 0]));
        assert!(!gen3_super_effective(&[5]));
    }
}
