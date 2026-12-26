use crate::world::World;
use pumpkin_macros::{Event, cancellable};
use pumpkin_util::math::position::BlockPos;
use std::sync::Arc;

/// An event that occurs when a raid is triggered.
#[cancellable]
#[derive(Event, Clone)]
pub struct RaidTriggerEvent {
    /// The world it happens in.
    pub world: Arc<World>,

    /// Raid center block position.
    pub pos: BlockPos,
}

impl RaidTriggerEvent {
    #[must_use]
    pub const fn new(world: Arc<World>, pos: BlockPos) -> Self {
        Self {
            world,
            pos,
            cancelled: false,
        }
    }
}
