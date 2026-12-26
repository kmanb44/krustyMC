#[allow(clippy::wildcard_imports)]
use super::*;
use crate::block::entities::BlockEntity;
use crate::block::entities::beacon::BeaconBlockEntity;
use crate::plugin::api::events::small::{Small, SmallEvent};
use pumpkin_inventory::Inventory;
use pumpkin_inventory::beacon_screen_handler::BeaconScreenHandler;
use pumpkin_protocol::java::server::play::SSetBeacon;

impl JavaClient {
    pub fn handle_set_beacon(&self, player: &Arc<Player>, packet: &SSetBeacon) {
        // Asked before the window is locked, which a plugin may want to close.
        let asked = beacon_change(player, packet);
        if asked.as_ref().is_some_and(|event| event.cancelled) {
            return;
        }
        let is_valid = {
            let screen_handler_lock = player
                .current_screen_handler
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone();
            let mut screen_handler = screen_handler_lock
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);

            let Some(beacon_handler) = screen_handler
                .as_any_mut()
                .downcast_mut::<BeaconScreenHandler>()
            else {
                debug!(
                    "Player {} interacted with invalid menu (expected beacon)",
                    player.gameprofile.name
                );
                return;
            };

            let Some(beacon_entity) = beacon_handler
                .inventory
                .as_any()
                .downcast_ref::<BeaconBlockEntity>()
            else {
                return;
            };

            // Check if payment slot has an item
            if beacon_entity
                .payment
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .is_empty()
            {
                return;
            }

            let levels = beacon_entity.levels.load(Ordering::Relaxed);
            let effect = |id: i32| (id >= 0).then_some(id);
            let (primary_id, secondary_id) = asked.as_ref().map_or_else(
                || {
                    (
                        packet.primary_effect.map(|v| v.0),
                        packet.secondary_effect.map(|v| v.0),
                    )
                },
                |event| (effect(event.value), effect(event.second_value)),
            );

            if asked.is_some()
                || BeaconBlockEntity::validate_effects(primary_id, secondary_id, levels)
            {
                beacon_entity
                    .primary_effect
                    .store(primary_id.unwrap_or(-1), Ordering::Relaxed);
                beacon_entity
                    .secondary_effect
                    .store(secondary_id.unwrap_or(-1), Ordering::Relaxed);

                // Remove 1 item from payment slot
                if asked.as_ref().is_none_or(|event| event.flag) {
                    beacon_entity.remove_stack_specific(0, 1);
                }
                beacon_entity.mark_dirty();

                screen_handler.sync_state();

                info!(
                    "Player {} updated beacon effects: primary {:?}, secondary {:?}",
                    player.gameprofile.name, primary_id, secondary_id
                );
                true
            } else {
                false
            }
        };

        if !is_valid {
            let primary_id = packet.primary_effect.map(|v| v.0);
            let secondary_id = packet.secondary_effect.map(|v| v.0);
            warn!(
                "Player {} tried to set invalid beacon effects: primary {:?}, secondary {:?}",
                player.gameprofile.name, primary_id, secondary_id
            );
            self.try_kick(&TextComponent::translate(
                "multiplayer.disconnect.generic",
                &[],
            ));
        }
    }
}

/// What plugins make of the effects a player picks, when those are allowed.
fn beacon_change(player: &Arc<Player>, packet: &SSetBeacon) -> Option<SmallEvent> {
    if !Small::BeaconEffect.is_wanted() {
        return None;
    }
    let primary = packet.primary_effect.map(|v| v.0);
    let secondary = packet.secondary_effect.map(|v| v.0);
    let position = {
        let window = player
            .current_screen_handler
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        let mut window = window
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let handler = window.as_any_mut().downcast_mut::<BeaconScreenHandler>()?;
        let beacon = handler
            .inventory
            .as_any()
            .downcast_ref::<BeaconBlockEntity>()?;
        let paid = !beacon
            .payment
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .is_empty();
        let levels = beacon.levels.load(Ordering::Relaxed);
        if !paid || !BeaconBlockEntity::validate_effects(primary, secondary, levels) {
            return None;
        }
        beacon.get_position()
    };
    Small::BeaconEffect.ask(&player.world(), |event| {
        event.entity = Some(player.entity_id());
        event.block_pos = position;
        event.value = primary.unwrap_or(-1);
        event.second_value = secondary.unwrap_or(-1);
        event.flag = true;
    })
}
