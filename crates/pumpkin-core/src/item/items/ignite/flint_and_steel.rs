use crate::block::registry::BlockActionResult;
use crate::entity::EntityBase;
use crate::entity::player::Player;
use crate::item::ItemBehaviour;
use crate::item::ItemMetadata;
use crate::server::Server;
use crate::world::World;
use pumpkin_data::BlockDirection;
use pumpkin_data::game_event::GameEvent;
use pumpkin_data::item::Item;
use pumpkin_data::item_stack::ItemStack;
use pumpkin_data::{Block, BlockStateId};
use pumpkin_util::math::position::BlockPos;
use pumpkin_util::math::vector3::Vector3;
use pumpkin_world::world::BlockFlags;
use std::sync::Arc;

use crate::item::items::ignite::ignition::Ignition;

pub struct FlintAndSteelItem;

impl ItemMetadata for FlintAndSteelItem {
    fn ids() -> Box<[u16]> {
        [Item::FLINT_AND_STEEL.id].into()
    }
}

impl ItemBehaviour for FlintAndSteelItem {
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
                let pitch = rand::RngExt::random::<f32>(&mut rand::rng()).mul_add(0.4, 0.8);
                world.play_sound_raw(
                    pumpkin_data::sound::Sound::ItemFlintandsteelUse as u16,
                    pumpkin_data::sound::SoundCategory::Players,
                    &pos.to_centered_f64(),
                    1.0,
                    pitch,
                );
                world.set_block_state(&pos, new_state_id, BlockFlags::NOTIFY_ALL);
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
            "FLINT_AND_STEEL",
            Some(player.get_entity()),
            None,
        );

        if ignited && player.gamemode.load() != pumpkin_util::GameMode::Creative {
            let _ = item.damage_item(1);
        }

        if ignited {
            BlockActionResult::Success
        } else {
            BlockActionResult::Fail
        }
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
