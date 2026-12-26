use crate::entity::player::Player;
use crate::world::World;
use pumpkin_data::Block;
use pumpkin_macros::{Event, cancellable};
use pumpkin_util::math::position::BlockPos;
use std::sync::Arc;

/// An event that occurs when a block ignites.
#[cancellable]
#[derive(Event, Clone)]
pub struct BlockIgniteEvent {
    /// The world it happens in.
    pub world: Arc<World>,

    /// The position of the ignited block.
    pub block_pos: BlockPos,

    /// The block that ignited this block.
    pub igniting_block: &'static Block,

    /// The player that ignited the block, if any.
    pub player: Option<Arc<Player>>,

    /// Bukkit `IgniteCause` name.
    pub cause: &'static str,

    /// Who or what lit it.
    pub entity_id: Option<i32>,

    /// The block that lit it, such as lava or a dispenser.
    pub source: Option<BlockPos>,
}

impl BlockIgniteEvent {
    #[must_use]
    pub const fn new(
        world: Arc<World>,
        block_pos: BlockPos,
        igniting_block: &'static Block,
        player: Option<Arc<Player>>,
        cause: &'static str,
        entity_id: Option<i32>,
        source: Option<BlockPos>,
    ) -> Self {
        Self {
            world,
            block_pos,
            igniting_block,
            player,
            cause,
            entity_id,
            source,
            cancelled: false,
        }
    }
}
