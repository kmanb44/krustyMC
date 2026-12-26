use pumpkin_data::BlockDirection;
use pumpkin_data::item_stack::ItemStack;
use pumpkin_util::Hand;
use std::sync::Arc;

use pumpkin_macros::{Event, cancellable};
use pumpkin_util::math::position::BlockPos;

use crate::{entity::player::Player, world::World};

/// An event that occurs when a player empties a bucket.
#[cancellable]
#[derive(Event, Clone)]
pub struct PlayerBucketEmptyEvent {
    pub world: Arc<World>,

    /// The player emptying the bucket.
    pub player: Arc<Player>,

    /// The target block position where the bucket is emptied.
    pub block_pos: BlockPos,

    /// The bucket item used.
    pub bucket: String,

    /// The block that was clicked; `block_pos` is the one that changes.
    pub clicked: BlockPos,

    /// The clicked side, unless an animal was milked.
    pub face: Option<BlockDirection>,

    /// The hand with the bucket.
    pub hand: Hand,

    /// What the player gets for the bucket; plugins may replace it.
    pub item: ItemStack,
}

impl PlayerBucketEmptyEvent {
    #[must_use]
    #[expect(clippy::too_many_arguments)]
    pub const fn new(
        world: Arc<World>,
        player: Arc<Player>,
        block_pos: BlockPos,
        bucket: String,
        clicked: BlockPos,
        face: Option<BlockDirection>,
        hand: Hand,
        item: ItemStack,
    ) -> Self {
        Self {
            world,
            player,
            block_pos,
            bucket,
            clicked,
            face,
            hand,
            item,
            cancelled: false,
        }
    }
}

/// An event that occurs when a player fills a bucket.
#[cancellable]
#[derive(Event, Clone)]
pub struct PlayerBucketFillEvent {
    pub world: Arc<World>,

    /// The player filling the bucket.
    pub player: Arc<Player>,

    /// The target block position being targeted for filling.
    pub block_pos: BlockPos,

    /// The bucket item used.
    pub bucket: String,

    /// The block that was clicked; `block_pos` is the one that changes.
    pub clicked: BlockPos,

    /// The clicked side, unless an animal was milked.
    pub face: Option<BlockDirection>,

    /// The hand with the bucket.
    pub hand: Hand,

    /// What the player gets for the bucket; plugins may replace it.
    pub item: ItemStack,
}

impl PlayerBucketFillEvent {
    #[must_use]
    #[expect(clippy::too_many_arguments)]
    pub const fn new(
        world: Arc<World>,
        player: Arc<Player>,
        block_pos: BlockPos,
        bucket: String,
        clicked: BlockPos,
        face: Option<BlockDirection>,
        hand: Hand,
        item: ItemStack,
    ) -> Self {
        Self {
            world,
            player,
            block_pos,
            bucket,
            clicked,
            face,
            hand,
            item,
            cancelled: false,
        }
    }
}
