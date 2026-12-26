use crate::entity::player::Player;
use pumpkin_macros::{Event, cancellable};
use pumpkin_util::math::position::BlockPos;
use std::sync::Arc;

/// An event that occurs when a player enters a bed.
#[cancellable]
#[derive(Event, Clone)]
pub struct PlayerBedEnterEvent {
    /// The player entering the bed.
    pub player: Arc<Player>,

    /// The position of the bed.
    pub bed_pos: BlockPos,

    /// Set when a plugin forbids it, whatever the problem was.
    pub denied: bool,

    /// Paper `BedRuleResult` name.
    pub can_set_spawn: &'static str,

    /// Paper `BedRuleResult` name.
    pub can_sleep: &'static str,

    /// Why the player cannot sleep, a Bukkit `BedEnterResult` name; such an event starts cancelled.
    pub problem: Option<&'static str>,
}

impl PlayerBedEnterEvent {
    #[must_use]
    pub const fn new(player: Arc<Player>, bed_pos: BlockPos) -> Self {
        Self {
            player,
            bed_pos,
            problem: None,
            can_sleep: "ALLOWED",
            can_set_spawn: "ALLOWED",
            denied: false,
            cancelled: false,
        }
    }
}

/// An event that occurs when a player cannot sleep in a bed. Cancelling it means nothing happens at all.
#[cancellable]
#[derive(Event, Clone)]
pub struct PlayerBedFailEnterEvent {
    /// The player who clicked the bed.
    pub player: Arc<Player>,

    /// The position of the bed.
    pub bed_pos: BlockPos,

    /// Why, a Bukkit `BedEnterResult` name.
    pub problem: &'static str,

    /// Paper `BedRuleResult` name.
    pub can_sleep: &'static str,

    /// Paper `BedRuleResult` name.
    pub can_set_spawn: &'static str,

    /// Whether the bed explodes; plugins may change it.
    pub will_explode: bool,

    /// What the player is told; plugins may change it.
    pub message: Option<pumpkin_util::text::TextComponent>,
}

/// An event that occurs when a player leaves a bed.
#[derive(Event, Clone)]
pub struct PlayerBedLeaveEvent {
    /// The player leaving the bed.
    pub player: Arc<Player>,

    /// The position of the bed.
    pub bed_pos: BlockPos,
}

impl PlayerBedLeaveEvent {
    #[must_use]
    pub const fn new(player: Arc<Player>, bed_pos: BlockPos) -> Self {
        Self { player, bed_pos }
    }
}
