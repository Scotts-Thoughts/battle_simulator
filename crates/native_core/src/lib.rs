//! The interface every native battle engine (`gen1_native`, `crystal_native`, `gen3_native`,
//! `gen4_native`) gives the simulator: why a battle stopped, what happened in it, and the
//! [`Controller`] that answers the battle menu. The simulator's recorder is written once against
//! these types (PLAN-native-gen1-4.md).

/// Why a battle stopped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The game ended the battle (the last enemy fainted, or it ended otherwise).
    Ended,
    /// The controller said stop (the simulator has its result: a knockout, a `lose when` rule).
    Controller,
    /// Something the port does not cover yet.
    Unsupported(String),
    /// The turn cap.
    TurnCap,
}

/// Something that happened, for the simulator's record of the battle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// A new turn began: the battle is at the top of the game's turn loop.
    TurnStart,
    /// The enemy AI picked its move for the turn.
    FoeChose { move_id: u16 },
    /// HP went down. `by_move` is the move that did it as an attack (0 for anything else:
    /// poison, recoil, weather, confusion), with `crit`.
    Damage { on_player: bool, amount: u16, hp_after: u16, by_move: u16, crit: bool },
    /// HP went up (healing, drain, items, Rest).
    Heal { on_player: bool, hp_after: u16 },
    /// An enemy Pokémon came out (party slot).
    FoeSentOut { slot: u8 },
    /// The player's Pokémon reached a new level.
    LevelUp { level: u8 },
    /// Something else changed that a `lose when` rule may look at (status, stat stages, ...).
    Changed,
}

/// The player's choice at the battle menu.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    /// The move slot (0-3).
    pub slot: u8,
}

/// The choices a battle `B` needs from outside.
pub trait Controller<B: ?Sized> {
    /// The battle menu is up: the move to use, or `None` to stop the battle here.
    fn choose_move(&mut self, battle: &B) -> Option<Choice>;
    /// A level-up offers `new_move` with every slot full: the slot to forget for it, or `None`
    /// to not learn it.
    fn learn_move(&mut self, battle: &B, new_move: u16) -> Option<u8>;
    /// Generation 1's Mimic, used by the player: the enemy's move slot (0-3) to copy from the
    /// "WHICH TECHNIQUE?" menu, or `None` for the one under the cursor when it opens (the first).
    fn mimic_pick(&mut self, _battle: &B) -> Option<u8> {
        None
    }
    /// Something happened; return false to stop the battle now.
    fn event(&mut self, battle: &B, event: &Event) -> bool;
}

/// SplitMix64: the parity stream every engine and the emulators' parity modes draw from. Each
/// call advances `state` and returns 64 fresh bits; the Game Boy games take their two RNG bytes
/// from the top 16 (`emu::parity_draw`), the later games a full word.
#[inline]
pub fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}
