use pumpkin_data::item_stack::ItemStack;
use pumpkin_macros::{Event, cancellable};
use pumpkin_util::math::position::BlockPos;
use std::sync::Arc;

use super::PlayerEvent;
use crate::entity::player::Player;

/// Fired before a player puts a plant into a flower pot or takes one out.
#[cancellable]
#[derive(Event, Clone)]
pub struct PlayerFlowerPotManipulateEvent {
    pub player: Arc<Player>,

    /// The position of the pot.
    pub block_pos: BlockPos,

    /// The plant.
    pub item: ItemStack,

    /// Whether the plant goes in.
    pub placing: bool,
}

impl PlayerEvent for PlayerFlowerPotManipulateEvent {
    fn get_player(&self) -> &Arc<Player> {
        &self.player
    }
}
