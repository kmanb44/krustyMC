use crate::world::World;
use pumpkin_data::item_stack::ItemStack;
use pumpkin_macros::{Event, cancellable};
use pumpkin_util::math::position::BlockPos;
use pumpkin_util::math::vector3::Vector3;
use std::sync::Arc;

/// An event that occurs when a block dispenses an item.
#[cancellable]
#[derive(Event, Clone)]
pub struct BlockDispenseEvent {
    /// The world it happens in.
    pub world: Arc<World>,

    pub block_pos: BlockPos,
    pub item_name: String,

    /// The one item that leaves; plugins may replace it.
    pub item: ItemStack,

    /// How fast a dropped item flies; plugins may change it.
    pub velocity: Vector3<f64>,

    /// The slot the item comes from.
    pub slot: usize,

    /// How many of it that slot holds.
    pub count: u8,
}

impl BlockDispenseEvent {
    #[must_use]
    pub fn new(
        world: Arc<World>,
        block_pos: BlockPos,
        item: ItemStack,
        velocity: Vector3<f64>,
    ) -> Self {
        Self {
            world,
            block_pos,
            item_name: item.item.registry_key.to_string(),
            item,
            velocity,
            slot: 0,
            count: 1,
            cancelled: false,
        }
    }
}
