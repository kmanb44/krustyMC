use pumpkin_macros::{Event, cancellable};

/// An event that occurs when loot is generated.
#[cancellable]
#[derive(Event, Clone)]
pub struct LootGenerateEvent {
    /// Loot table identifier.
    pub loot_table: String,

    /// The world of the container.
    pub world: uuid::Uuid,

    pub position: pumpkin_util::math::vector3::Vector3<f64>,

    /// The container when it is a block.
    pub block: Option<pumpkin_util::math::position::BlockPos>,

    /// The container when it is an entity.
    pub holder_id: Option<i32>,

    /// Who opened it.
    pub entity_id: Option<i32>,

    pub luck: f32,

    /// What it gets; plugins may change it.
    pub loot: Vec<pumpkin_data::item_stack::ItemStack>,
}

impl LootGenerateEvent {
    #[must_use]
    pub const fn new(loot_table: String) -> Self {
        Self {
            loot_table,
            world: uuid::Uuid::nil(),
            position: pumpkin_util::math::vector3::Vector3::new(0.0, 0.0, 0.0),
            block: None,
            holder_id: None,
            entity_id: None,
            luck: 0.0,
            loot: Vec::new(),
            cancelled: false,
        }
    }
}
