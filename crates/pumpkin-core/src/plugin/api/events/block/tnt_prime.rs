use crate::world::World;
use pumpkin_macros::{Event, cancellable};
use pumpkin_util::math::position::BlockPos;
use std::sync::Arc;

/// An event that occurs when TNT is primed.
#[cancellable]
#[derive(Event, Clone)]
pub struct TNTPrimeEvent {
    /// The world it happens in.
    pub world: Arc<World>,

    pub block_pos: BlockPos,
    pub prime_reason: String,

    /// Who or what lit it.
    pub entity_id: Option<i32>,
}

impl TNTPrimeEvent {
    #[must_use]
    pub const fn new(
        world: Arc<World>,
        block_pos: BlockPos,
        prime_reason: String,
        entity_id: Option<i32>,
    ) -> Self {
        Self {
            world,
            block_pos,
            prime_reason,
            entity_id,
            cancelled: false,
        }
    }
}
