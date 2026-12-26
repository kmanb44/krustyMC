use crate::world::World;
use pumpkin_macros::{Event, cancellable};
use pumpkin_util::math::position::BlockPos;
use std::sync::Arc;

/// An event that occurs when an item is consumed as fuel in a furnace.
#[cancellable]
#[derive(Event, Clone)]
pub struct FurnaceBurnEvent {
    /// The world it happens in.
    pub world: Arc<World>,

    /// The position of the furnace block.
    pub block_pos: BlockPos,

    /// The registry key of the fuel item.
    pub fuel_item: String,

    /// The burn time in ticks.
    pub burn_time: u32,
}

impl FurnaceBurnEvent {
    #[must_use]
    pub const fn new(
        world: Arc<World>,
        block_pos: BlockPos,
        fuel_item: String,
        burn_time: u32,
    ) -> Self {
        Self {
            world,
            block_pos,
            fuel_item,
            burn_time,
            cancelled: false,
        }
    }
}
