pub mod armor_stand;
pub mod cushion;
pub mod display;
pub mod end_crystal;
pub mod item_frame;
pub mod leash_knot;
pub mod mannequin;
pub mod painting;

use std::sync::Arc;

use pumpkin_data::BlockDirection;
use pumpkin_data::damage::DamageType;
use pumpkin_util::math::position::BlockPos;

use super::{Entity, EntityBase, player::Player};
use crate::plugin::api::events::{
    entity::{
        entity_damage::EntityDamageEvent, entity_damage_by_entity::EntityDamageByEntityEvent,
    },
    hanging::{
        hanging_break::HangingBreakEvent, hanging_break_by_entity::HangingBreakByEntityEvent,
        hanging_place::HangingPlaceEvent,
    },
};

/// Fires the damage event of an entity without health, `false` when a plugin cancelled the hit.
pub(crate) fn damage_allowed(
    entity: &Entity,
    amount: f32,
    damage_type: DamageType,
    source: Option<&dyn EntityBase>,
) -> bool {
    let Some(server) = entity.world.load().server.upgrade() else {
        return true;
    };
    if let Some(damager) = source {
        let mut event = EntityDamageByEntityEvent {
            world: entity.world.load_full(),
            entity_id: entity.entity_id,
            damager_id: damager.get_entity().entity_id,
            shooter_uuid: None,
            damage: amount,
            cause: crate::plugin::api::events::entity::damage_type_name(damage_type).to_string(),
            modifiers: Vec::new(),
            causing_id: None,
            sweep: false,
            critical: false,
            cancelled: false,
        };
        event = server.plugin_manager.fire_blocking(&server, event);
        !event.cancelled
    } else {
        let mut event = EntityDamageEvent::new(
            entity.world.load_full(),
            entity.entity_id,
            damage_type,
            amount,
        );
        event = server.plugin_manager.fire_blocking(&server, event);
        !event.cancelled
    }
}

/// Fires the break event of an item frame or painting, `false` when a plugin keeps it on the wall.
pub(crate) fn hanging_break_allowed(entity: &Entity, source: Option<&dyn EntityBase>) -> bool {
    let world = entity.world.load();
    let (Some(server), Some(hanging)) = (
        world.server.upgrade(),
        world.get_entity_by_id(entity.entity_id),
    ) else {
        return true;
    };
    let remover = source.and_then(|source| {
        let id = source.get_entity().entity_id;
        world
            .get_player_by_id(id)
            .map(|player| player as Arc<dyn EntityBase>)
            .or_else(|| world.get_entity_by_id(id))
    });
    if let Some(remover) = remover {
        let mut event = HangingBreakByEntityEvent::new(hanging, remover);
        event = server.plugin_manager.fire_blocking(&server, event);
        !event.cancelled
    } else {
        let mut event = HangingBreakEvent::new(hanging, None);
        event = server.plugin_manager.fire_blocking(&server, event);
        !event.cancelled
    }
}

/// Fires the place event of an item frame or painting, `false` when a plugin does not allow it.
pub(crate) fn hanging_place_allowed(
    hanging: Arc<dyn EntityBase>,
    player: &Player,
    support: BlockPos,
    face: BlockDirection,
) -> bool {
    let world = player.world();
    let Some(server) = world.server.upgrade() else {
        return true;
    };
    let mut event = HangingPlaceEvent::new(
        hanging.clone(),
        world.get_player_by_id(player.entity_id()),
        support,
        face,
    );
    event = world.while_spawning(&hanging, || {
        server.plugin_manager.fire_blocking(&server, event)
    });
    !event.cancelled
}
