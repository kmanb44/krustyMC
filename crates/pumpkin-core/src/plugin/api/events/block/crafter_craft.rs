use pumpkin_data::item_stack::ItemStack;
use pumpkin_macros::{Event, cancellable};
use pumpkin_util::math::position::BlockPos;
use std::sync::Arc;

use crate::world::World;

/// An event that occurs when an automated crafter crafts an item.
#[cancellable]
#[derive(Event, Clone)]
pub struct CrafterCraftEvent {
    pub block_pos: BlockPos,
    pub world: Arc<World>,
    pub result: ItemStack,

    /// What is in its nine slots.
    pub contents: Vec<ItemStack>,
}

impl CrafterCraftEvent {
    #[must_use]
    pub const fn new(
        block_pos: BlockPos,
        world: Arc<World>,
        result: ItemStack,
        contents: Vec<ItemStack>,
    ) -> Self {
        Self {
            block_pos,
            world,
            result,
            contents,
            cancelled: false,
        }
    }
}
