use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use pumpkin_data::item_stack::ItemStack;
use pumpkin_macros::{Event, cancellable};
use pumpkin_util::math::position::BlockPos;
use uuid::Uuid;

use crate::server::Server;
use crate::world::World;

/// What a [`SmallEvent`] is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Small {
    TargetHit,
    ItemCooldown,
    PickBlock,
    PickEntity,
    InsertLecternBook,
    ClientLoaded,
    StartSpectating,
    StopSpectating,
    WhitelistToggle,
    Jump,
    BeaconEffect,
    Compost,
    MapFilled,
    SignCommand,
    EndermanEscape,
    EndermanAttack,
    WitchThrow,
    WitchConsume,
    WitchReady,
    Difficulty,
    GameRule,
    BorderCenter,
    BorderSize,
    ItemFrame,
    PickupExperience,
    LaunchProjectile,
    RaidTrigger,
    RaidWave,
    RaidFinish,
    RaidStop,
    Trade,
    CommandError,
    EntityAdd,
    CreeperIgnite,
    HorseTrap,
    StopUsing,
    ReadyArrow,
    AttackReset,
    PuffState,
    ShearBlock,
    ClientTickEnd,
    ResourcesReloaded,
    DeepSleep,
    DispenseFail,
    ElderGuardian,
    ShieldDisable,
    LoadCrossbow,
    BeaconPower,
    EndGateway,
    Configure,
    TransportTarget,
    SlimeSwim,
    SlimeWander,
    SlimeTarget,
    SlimeTurn,
    LecternPage,
    ClientOptions,
    PlaceEntity,
    SlotChange,
    TrackEntity,
    UntrackEntity,
    ChunkLoad,
    ChunkUnload,
    Criterion,
    FertilizeEgg,
    LoomPattern,
    StonecutterRecipe,
    AnvilDamage,
    DragonEgg,
    WhitelistChange,
}

/// The kinds any plugin listens to, one bit each.
static WANTED: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

impl Small {
    /// From now on, plugins are asked about this.
    pub fn want(self) {
        WANTED[self as usize / 64].fetch_or(1 << (self as usize % 64), Ordering::Relaxed);
    }

    #[must_use]
    pub fn is_wanted(self) -> bool {
        WANTED[self as usize / 64].load(Ordering::Relaxed) & (1 << (self as usize % 64)) != 0
    }

    /// Asks the plugins; `None` when none of them listens. Hold no lock while calling this.
    pub fn ask(self, world: &World, fill: impl FnOnce(&mut SmallEvent)) -> Option<SmallEvent> {
        if !self.is_wanted() {
            return None;
        }
        self.ask_server(&world.server.upgrade()?, |event| {
            event.world = world.uuid;
            fill(event);
        })
    }

    pub fn ask_server(
        self,
        server: &Arc<Server>,
        fill: impl FnOnce(&mut SmallEvent),
    ) -> Option<SmallEvent> {
        if !self.is_wanted() {
            return None;
        }
        let mut event = SmallEvent::new(self);
        fill(&mut event);
        Some(crate::entity::mob::without_waiting_for_brains(move || {
            event = server.plugin_manager.fire_blocking(server, event);
            event
        }))
    }

    /// Tells plugins at the start of the next tick that a player got or lost these chunks.
    pub fn tell_chunks(
        self,
        world: &World,
        player: &crate::entity::player::Player,
        chunks: impl Iterator<Item = pumpkin_util::math::vector2::Vector2<i32>>,
    ) {
        if !self.is_wanted() {
            return;
        }
        for chunk in chunks {
            let mut news = SmallEvent::new(self);
            news.entity = Some(player.entity_id());
            news.block_pos = BlockPos::new(chunk.x << 4, 0, chunk.y << 4);
            world.small_news.push(news);
        }
    }

    /// Whether a plugin forbids it.
    pub fn is_refused(self, world: &World, fill: impl FnOnce(&mut SmallEvent)) -> bool {
        self.ask(world, fill).is_some_and(|event| event.cancelled)
    }
}

/// Whether plugins let someone onto the whitelist, or off it. Hold no lock on the whitelist.
// shortcut: the management protocol (`allowlist/add` and so on) doesn't ask; add it there when someone uses it.
pub fn may_change_whitelist(server: &Arc<Server>, id: Uuid, name: &str, add: bool) -> bool {
    !Small::WhitelistChange
        .ask_server(server, |event| {
            event.text = id.to_string();
            event.name = name.to_string();
            event.flag = add;
        })
        .is_some_and(|event| event.cancelled)
}

/// Whether plugins let `player` put down `entity`, which isn't in the world yet, with `item`.
pub fn may_place(
    world: &World,
    player: &crate::entity::player::Player,
    entity: Arc<dyn crate::entity::EntityBase>,
    item: &pumpkin_data::item::Item,
    block_pos: BlockPos,
    face: pumpkin_data::BlockDirection,
) -> bool {
    !Small::PlaceEntity.is_wanted()
        || !world.while_spawning(&entity, || {
            Small::PlaceEntity.is_refused(world, |event| {
                event.entity = Some(player.entity_id());
                event.other = Some(entity.get_entity().entity_id);
                event.block_pos = block_pos;
                event.name = format!("{face:?}").to_uppercase();
                event.flag = player.inventory.held_item().item.id == item.id;
            })
        })
}

/// How long the shield of `player` stays down after a blow that disables it; 0 is not at all.
pub fn shield_cooldown(
    player: &dyn crate::entity::EntityBase,
    attacker: Option<i32>,
    ticks: i32,
) -> i32 {
    let entity = player.get_entity();
    if ticks <= 0 || player.get_player().is_none() {
        return ticks;
    }
    Small::ShieldDisable
        .ask(&entity.world.load(), |event| {
            event.entity = Some(entity.entity_id);
            event.other = attacker;
            event.value = ticks;
        })
        .map_or(ticks, |event| if event.cancelled { 0 } else { event.value })
}

/// Something small that plugins can watch, change or stop. What the fields hold depends on the kind.
#[cancellable]
#[derive(Event, Clone)]
pub struct SmallEvent {
    pub kind: Small,
    pub world: Uuid,

    /// The entity it happens to, by its id.
    pub entity: Option<i32>,

    /// The other entity that has a part in it.
    pub other: Option<i32>,
    pub block_pos: BlockPos,
    pub item: ItemStack,
    pub second_item: ItemStack,
    pub text: String,
    pub name: String,
    pub value: i32,
    pub second_value: i32,
    pub number: f64,
    pub second_number: f64,
    pub flag: bool,
}

impl SmallEvent {
    /// Asks the plugins about an event that is filled in already.
    pub fn send(self, world: &World) -> Option<Self> {
        self.kind.ask(world, |event| {
            *event = Self {
                world: event.world,
                ..self
            };
        })
    }

    #[must_use]
    pub fn new(kind: Small) -> Self {
        Self {
            kind,
            world: Uuid::nil(),
            entity: None,
            other: None,
            block_pos: BlockPos::new(0, 0, 0),
            item: ItemStack::EMPTY.clone(),
            second_item: ItemStack::EMPTY.clone(),
            text: String::new(),
            name: String::new(),
            value: 0,
            second_value: 0,
            number: 0.0,
            second_number: 0.0,
            flag: false,
            cancelled: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Small;

    #[test]
    fn only_wanted_kinds_are_asked() {
        assert!(!Small::TargetHit.is_wanted());
        Small::LaunchProjectile.want();
        assert!(Small::LaunchProjectile.is_wanted() && !Small::TargetHit.is_wanted());
        // Two kinds that share a bit in different words.
        assert!(Small::FertilizeEgg as usize >= 64);
        Small::FertilizeEgg.want();
        assert!(Small::FertilizeEgg.is_wanted() && !Small::TargetHit.is_wanted());
    }
}
