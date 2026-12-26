use std::sync::Arc;

use pumpkin_data::damage::DamageType;
use pumpkin_macros::{Event, cancellable};

use crate::world::World;

/// An event that occurs when an entity takes damage.
#[cancellable]
#[derive(Event, Clone)]
pub struct EntityDamageEvent {
    pub world: Arc<World>,

    /// The ID of the entity taking damage.
    pub entity_id: i32,

    /// The amount of damage taken.
    pub damage: f32,

    /// The damage type.
    pub damage_type: DamageType,

    /// An `EntityDamageByEntityEvent` or `EntityDamageByBlockEvent` for the same hit follows.
    pub more_specific_follows: bool,

    /// What the cooldown after the last hit, freezing, the helmet, blocking, armor, resistance, enchantments and
    /// absorption add to the damage; negative where they take from it.
    pub modifiers: Vec<f32>,
}

impl EntityDamageEvent {
    #[must_use]
    pub const fn new(
        world: Arc<World>,
        entity_id: i32,
        damage_type: DamageType,
        damage_amount: f32,
    ) -> Self {
        Self {
            world,
            entity_id,
            damage: damage_amount,
            damage_type,
            more_specific_follows: false,
            modifiers: Vec::new(),
            cancelled: false,
        }
    }
}
