use crate::world::World;
use pumpkin_macros::{Event, cancellable};
use pumpkin_util::math::position::BlockPos;
use std::sync::Arc;

/// An event that occurs when a hopper searches for a container inventory.
#[cancellable]
#[derive(Event, Clone)]
pub struct HopperInventorySearchEvent {
    /// The world it happens in.
    pub world: Arc<World>,

    /// The block position of the hopper.
    pub block_pos: BlockPos,

    /// The target search position.
    pub search_pos: BlockPos,
}

impl HopperInventorySearchEvent {
    #[must_use]
    pub const fn new(world: Arc<World>, block_pos: BlockPos, search_pos: BlockPos) -> Self {
        Self {
            world,
            block_pos,
            search_pos,
            cancelled: false,
        }
    }
}
