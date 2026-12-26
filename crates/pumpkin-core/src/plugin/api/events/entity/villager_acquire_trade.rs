use pumpkin_macros::{Event, cancellable};

/// An event that occurs when a villager acquires a new trade.
#[cancellable]
#[derive(Event, Clone)]
pub struct VillagerAcquireTradeEvent {
    /// The ID of the villager entity.
    pub entity_id: i32,

    /// The trade recipe index.
    pub recipe_index: i32,
}

/// Whether plugins let a villager keep the trade it just got, which is the one at `index`.
// shortcut: wandering traders don't ask; do the same in their `generate_trades` when a plugin
// needs it.
pub(crate) fn may_acquire(entity: &crate::entity::Entity, index: usize) -> bool {
    let Some(server) = entity.world.load().server.upgrade() else {
        return true;
    };
    let mut event = VillagerAcquireTradeEvent {
        entity_id: entity.entity_id,
        recipe_index: index as i32,
        cancelled: false,
    };
    event = server.plugin_manager.fire_blocking(&server, event);
    !event.cancelled
}
