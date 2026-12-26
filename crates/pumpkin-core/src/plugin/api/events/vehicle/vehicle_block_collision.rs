use pumpkin_macros::{Event, cancellable};
use pumpkin_util::math::position::BlockPos;

/// An event that occurs when a vehicle collides with a block.
#[cancellable]
#[derive(Event, Clone)]
pub struct VehicleBlockCollisionEvent {
    /// The ID of the vehicle entity.
    pub vehicle_id: i32,
    /// Position of the collided block.
    pub block_pos: BlockPos,

    /// How fast the vehicle wanted to move.
    pub velocity: pumpkin_util::math::vector3::Vector3<f64>,
}

impl VehicleBlockCollisionEvent {
    #[must_use]
    pub const fn new(vehicle_id: i32, block_pos: BlockPos) -> Self {
        Self {
            vehicle_id,
            block_pos,
            velocity: pumpkin_util::math::vector3::Vector3::new(0.0, 0.0, 0.0),
            cancelled: false,
        }
    }
}
