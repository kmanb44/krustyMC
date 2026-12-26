use crate::world::World;
use pumpkin_macros::{Event, cancellable};
use pumpkin_util::math::vector3::Vector3;
use std::sync::Arc;

/// An event that occurs when a lightning bolt strikes in a world.
#[cancellable]
#[derive(Event, Clone)]
pub struct LightningStrikeEvent {
    /// The world it strikes in.
    pub world: Arc<World>,

    /// The location of the strike.
    pub position: Vector3<f64>,

    /// Whether this strike was spawned by an effect.
    pub is_effect: bool,

    /// The bolt.
    pub entity_id: i32,

    /// Bukkit `LightningStrikeEvent.Cause` name.
    pub cause: &'static str,
}

impl LightningStrikeEvent {
    #[must_use]
    pub const fn new(
        world: Arc<World>,
        position: Vector3<f64>,
        is_effect: bool,
        entity_id: i32,
        cause: &'static str,
    ) -> Self {
        Self {
            world,
            position,
            is_effect,
            entity_id,
            cause,
            cancelled: false,
        }
    }
}
