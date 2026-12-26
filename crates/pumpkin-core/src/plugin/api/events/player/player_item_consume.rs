use crate::entity::player::Player;
use pumpkin_data::item_stack::ItemStack;
use pumpkin_macros::{Event, cancellable};
use pumpkin_util::Hand;
use std::sync::Arc;

/// An event that occurs when a player consumes an item (food, potion, etc.).
#[cancellable]
#[derive(Event, Clone)]
pub struct PlayerItemConsumeEvent {
    /// The player consuming the item.
    pub player: Arc<Player>,

    /// The registry name of the item being consumed.
    pub item_name: String,

    /// The item whose effects apply. Plugins may replace it.
    pub item: ItemStack,

    /// The hand that holds the item.
    pub hand: Hand,
}

impl PlayerItemConsumeEvent {
    #[must_use]
    pub fn new(player: Arc<Player>, item: ItemStack, hand: Hand) -> Self {
        Self {
            player,
            item_name: item.item.registry_key.to_string(),
            item,
            hand,
            cancelled: false,
        }
    }
}
