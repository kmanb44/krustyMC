use crate::world::World;
use pumpkin_macros::{Event, cancellable};
use pumpkin_util::math::position::BlockPos;
use std::sync::Arc;

/// An event that occurs when a furnace starts smelting an item.
#[cancellable]
#[derive(Event, Clone)]
pub struct FurnaceStartSmeltEvent {
    /// The world it happens in.
    pub world: Arc<World>,

    /// The position of the furnace block.
    pub block_pos: BlockPos,

    /// The registry key of the item to smelt.
    pub source_item: String,

    /// Total cooking time required in ticks.
    pub cooking_time: u32,
}

impl FurnaceStartSmeltEvent {
    #[must_use]
    pub const fn new(
        world: Arc<World>,
        block_pos: BlockPos,
        source_item: String,
        cooking_time: u32,
    ) -> Self {
        Self {
            world,
            block_pos,
            source_item,
            cooking_time,
            cancelled: false,
        }
    }
}
