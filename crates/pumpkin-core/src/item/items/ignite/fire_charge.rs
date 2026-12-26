use pumpkin_data::BlockDirection;
use pumpkin_data::game_event::GameEvent;
use pumpkin_data::item::Item;
use pumpkin_data::item_stack::ItemStack;
use pumpkin_data::sound::Sound;
use pumpkin_data::sound::SoundCategory;
use pumpkin_data::{Block, BlockStateId};
use pumpkin_util::math::position::BlockPos;
use pumpkin_util::math::vector3::Vector3;
use pumpkin_world::world::BlockFlags;
use rand::{RngExt, rng};
use std::sync::Arc;

use crate::block::registry::BlockActionResult;
use crate::entity::EntityBase;
use crate::entity::player::Player;
use crate::item::items::ignite::ignition::Ignition;
use crate::item::{ItemBehaviour, ItemMetadata};
use crate::server::Server;
use crate::world::World;

pub struct FireChargeItem;

impl ItemMetadata for FireChargeItem {
    fn ids() -> Box<[u16]> {
        [Item::FIRE_CHARGE.id].into()
    }
}

impl ItemBehaviour for FireChargeItem {
    fn use_on_block(
        &self,
        item: &mut ItemStack,
        player: &Player,
        location: BlockPos,
        face: BlockDirection,
        _cursor_pos: Vector3<f32>,
        block: &Block,
        _server: &Server,
    ) -> BlockActionResult {
        let world = player.world();
        let ignited = Ignition::ignite_block(
            |world: Arc<World>, pos: BlockPos, new_state_id: BlockStateId| {
                world.set_block_state(&pos, new_state_id, BlockFlags::NOTIFY_ALL);

                let pitch = (rng().random::<f32>() - rng().random::<f32>()).mul_add(0.2, 1.0);
                world.play_sound_fine(
                    Sound::ItemFirechargeUse,
                    SoundCategory::Blocks,
                    &pos.to_centered_f64(),
                    1.0,
                    pitch,
                );
                let event = if pos == location {
                    GameEvent::BlockChange
                } else {
                    GameEvent::BlockPlace
                };
                world.emit_game_event(event.name(), pos.to_f64());
            },
            &world,
            location,
            location.offset(face.to_offset()),
            block,
            "FIREBALL",
            Some(player.get_entity()),
            None,
        );

        if ignited {
            if player.gamemode.load() != pumpkin_util::GameMode::Creative {
                item.decrement(1);
            }
            BlockActionResult::Success
        } else {
            BlockActionResult::Fail
        }
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
