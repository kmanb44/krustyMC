use crate::entity::player::Player;
use pumpkin_data::damage::DamageType;
use pumpkin_data::item_stack::ItemStack;
use pumpkin_macros::{Event, cancellable};
use pumpkin_util::text::TextComponent;
use std::sync::Arc;

/// How an entity died and what it leaves behind.
#[derive(Clone)]
pub struct Death {
    pub damage_type: DamageType,
    /// The entity that did the damage, the arrow for example.
    pub direct_entity_id: Option<i32>,
    /// The entity behind the damage, the archer for example.
    pub causing_entity_id: Option<i32>,
    /// The items that drop. Plugins may change them.
    pub drops: Vec<ItemStack>,
    /// The health the entity goes on with if the event is cancelled, full health if `None`.
    pub revive_health: Option<f32>,
}

impl Default for Death {
    fn default() -> Self {
        Self {
            damage_type: DamageType::GENERIC,
            direct_entity_id: None,
            causing_entity_id: None,
            drops: Vec::new(),
            revive_health: None,
        }
    }
}

/// An event that occurs when an entity other than a player dies.
#[cancellable]
#[derive(Event, Clone)]
pub struct EntityDeathEvent {
    /// The ID of the entity that died.
    pub entity_id: i32,

    /// The amount of experience dropped by the entity.
    pub dropped_exp: i32,

    pub death: Death,
}

impl EntityDeathEvent {
    #[must_use]
    pub const fn new(entity_id: i32, dropped_exp: i32, death: Death) -> Self {
        Self {
            entity_id,
            dropped_exp,
            death,
            cancelled: false,
        }
    }
}

/// An event that occurs when a player dies.
#[cancellable]
#[derive(Event, Clone)]
pub struct PlayerDeathEvent {
    /// The player that died.
    pub player: Arc<Player>,

    /// The death message to be broadcasted.
    pub death_message: TextComponent,

    /// The amount of experience dropped by the player.
    pub dropped_exp: i32,

    /// Whether the player keeps their inventory upon death.
    pub keep_inventory: bool,

    /// Whether everyone sees the death message.
    pub show_death_message: bool,

    /// The level, points in it and total points after the respawn, `None` to keep them.
    pub new_experience: Option<(i32, i32, i32)>,

    pub death: Death,
}

impl PlayerDeathEvent {
    #[must_use]
    pub const fn new(
        player: Arc<Player>,
        death_message: TextComponent,
        dropped_exp: i32,
        death: Death,
    ) -> Self {
        Self {
            player,
            death_message,
            dropped_exp,
            keep_inventory: false,
            show_death_message: true,
            new_experience: Some((0, 0, 0)),
            death,
            cancelled: false,
        }
    }
}
