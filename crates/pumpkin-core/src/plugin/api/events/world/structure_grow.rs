use crate::entity::player::Player;
use crate::world::World;
use pumpkin_data::BlockStateId;
use pumpkin_macros::{Event, cancellable};
use pumpkin_util::math::position::BlockPos;
use std::sync::Arc;

/// The type of structure growing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeType {
    Oak,
    Spruce,
    Birch,
    Jungle,
    Acacia,
    DarkOak,
    Mangrove,
    Cherry,
    Poplar,
    Azalea,
    BrownMushroom,
    RedMushroom,
    Custom,
}

/// An event that occurs when a structure (like a tree or mushroom) grows.
#[cancellable]
#[derive(Event, Clone)]
pub struct StructureGrowEvent {
    /// The world it happens in.
    pub world: Arc<World>,

    /// The origin block position where growth started.
    pub block_pos: BlockPos,

    /// The type of structure growing.
    pub species: TreeType,

    /// Whether bone meal was used.
    pub bone_meal: bool,

    /// Bukkit `TreeType` name, when it is known better than `species`.
    pub tree: Option<&'static str>,

    /// Who used the bone meal.
    pub player: Option<Arc<Player>>,

    /// The blocks it consists of; plugins may change them.
    pub blocks: Vec<(BlockPos, BlockStateId)>,
}

impl StructureGrowEvent {
    #[must_use]
    pub const fn new(
        world: Arc<World>,
        block_pos: BlockPos,
        species: TreeType,
        bone_meal: bool,
    ) -> Self {
        Self {
            world,
            block_pos,
            species,
            bone_meal,
            tree: None,
            player: None,
            blocks: Vec::new(),
            cancelled: false,
        }
    }
}
