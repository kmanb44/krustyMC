use crate::world::World;
use pumpkin_data::item_stack::ItemStack;
use pumpkin_macros::{Event, cancellable};
use pumpkin_util::math::position::BlockPos;
use std::sync::Arc;

/// An event that occurs when a furnace smelts an item.
#[cancellable]
#[derive(Event, Clone)]
pub struct FurnaceSmeltEvent {
    /// The position of the furnace block.
    pub block_pos: BlockPos,

    /// The source item being smelted.
    pub source_item: String,

    /// The resulting smelted item.
    pub result_item: String,

    /// The world of the furnace.
    pub world: Option<Arc<World>>,

    /// The items being smelted.
    pub source: ItemStack,

    /// What they turn into. Plugins may change it.
    pub result: ItemStack,

    /// The recipe.
    pub recipe_id: String,
}

impl FurnaceSmeltEvent {
    #[must_use]
    pub fn new(
        block_pos: BlockPos,
        world: Arc<World>,
        source: ItemStack,
        result: ItemStack,
        recipe_id: String,
    ) -> Self {
        Self {
            block_pos,
            source_item: source.item.registry_key.to_string(),
            result_item: result.item.registry_key.to_string(),
            world: Some(world),
            source,
            result,
            recipe_id,
            cancelled: false,
        }
    }
}
