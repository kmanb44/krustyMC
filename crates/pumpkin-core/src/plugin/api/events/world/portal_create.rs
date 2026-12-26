use crate::world::World;
use pumpkin_data::BlockStateId;
use pumpkin_macros::{Event, cancellable};
use pumpkin_util::math::position::BlockPos;
use std::sync::Arc;

/// The type of portal created.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortalType {
    Nether,
    End,
    Custom,
}

/// An event that occurs when a nether or end portal frame/block is created.
#[cancellable]
#[derive(Event, Clone)]
pub struct PortalCreateEvent {
    /// The world it happens in.
    pub world: Arc<World>,

    /// The block position of the portal creation.
    pub block_pos: BlockPos,

    /// The type of portal created.
    pub portal_type: PortalType,

    /// Bukkit `CreateReason` name.
    pub reason: &'static str,

    /// The frame and portal blocks.
    pub blocks: Vec<(BlockPos, BlockStateId)>,

    /// Who or what made it.
    pub entity_id: Option<i32>,
}

impl PortalCreateEvent {
    #[must_use]
    pub const fn new(
        world: Arc<World>,
        block_pos: BlockPos,
        portal_type: PortalType,
        reason: &'static str,
        blocks: Vec<(BlockPos, BlockStateId)>,
        entity_id: Option<i32>,
    ) -> Self {
        Self {
            world,
            block_pos,
            portal_type,
            reason,
            blocks,
            entity_id,
            cancelled: false,
        }
    }
}
