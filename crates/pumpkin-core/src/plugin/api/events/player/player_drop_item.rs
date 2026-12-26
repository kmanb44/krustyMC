use crate::entity::player::Player;
use pumpkin_macros::{Event, cancellable};
use std::sync::Arc;

/// An event that occurs when a player drops an item.
#[cancellable]
#[derive(Event, Clone)]
pub struct PlayerDropItemEvent {
    /// The player dropping the item.
    pub player: Arc<Player>,

    /// The registry name of the dropped item.
    pub item_name: String,

    /// The stack count of dropped items.
    pub count: u8,

    /// The item entity, which spawns if no plugin cancels the event.
    pub item_entity_id: i32,
}

impl PlayerDropItemEvent {
    #[must_use]
    pub const fn new(
        player: Arc<Player>,
        item_name: String,
        count: u8,
        item_entity_id: i32,
    ) -> Self {
        Self {
            player,
            item_name,
            count,
            item_entity_id,
            cancelled: false,
        }
    }
}
