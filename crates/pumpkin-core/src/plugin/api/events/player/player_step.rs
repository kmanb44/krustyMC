use std::sync::Arc;

use crate::entity::player::Player;
use pumpkin_macros::{Event, cancellable};
use pumpkin_util::math::position::BlockPos;

use super::PlayerEvent;

/// A player steps on something that reacts to it: a pressure plate, a tripwire, farmland, a turtle egg.
///
/// When cancelled, the block doesn't notice the player.
#[cancellable]
#[derive(Event, Clone)]
pub struct PlayerStepEvent {
    /// The player.
    pub player: Arc<Player>,

    /// What the player steps on.
    pub block_pos: BlockPos,
}

impl PlayerStepEvent {
    #[must_use]
    pub const fn new(player: Arc<Player>, block_pos: BlockPos) -> Self {
        Self {
            player,
            block_pos,
            cancelled: false,
        }
    }
}

impl PlayerEvent for PlayerStepEvent {
    fn get_player(&self) -> &Arc<Player> {
        &self.player
    }
}
