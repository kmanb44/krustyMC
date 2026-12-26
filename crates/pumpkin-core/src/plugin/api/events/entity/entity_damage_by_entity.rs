use std::sync::Arc;

use pumpkin_macros::{Event, cancellable};
use uuid::Uuid;

use crate::world::World;

/// An event that occurs when an entity takes damage from another entity.
#[cancellable]
#[derive(Event, Clone)]
pub struct EntityDamageByEntityEvent {
    pub world: Arc<World>,

    /// The ID of the entity taking damage.
    pub entity_id: i32,

    /// The ID of the damaging entity.
    pub damager_id: i32,

    /// The UUID of the projectile shooter / indirect owner, if different from the direct damager.
    pub shooter_uuid: Option<Uuid>,

    /// The amount of damage dealt.
    pub damage: f32,

    /// The damage cause.
    pub cause: String,

    /// What the cooldown after the last hit, freezing, the helmet, blocking, armor, resistance, enchantments and
    /// absorption add to the damage; negative where they take from it.
    pub modifiers: Vec<f32>,

    /// The entity behind it, such as the shooter of an arrow.
    pub causing_id: Option<i32>,

    /// A hit of a sweeping sword on someone nearby.
    pub sweep: bool,

    /// A player's critical hit.
    pub critical: bool,
}
