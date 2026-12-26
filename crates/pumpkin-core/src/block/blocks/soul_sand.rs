use pumpkin_macros::pumpkin_block;

use crate::block::{BlockBehaviour, OnNeighborUpdateArgs, PathComputationType, PlacedArgs};

#[pumpkin_block("minecraft:soul_sand")]
pub struct SoulSandBlock;

impl BlockBehaviour for SoulSandBlock {
    fn placed(&self, args: PlacedArgs<'_>) {
        super::bubble_column::support_changed(args.world, *args.position);
    }

    fn on_neighbor_update(&self, args: OnNeighborUpdateArgs<'_>) {
        super::bubble_column::support_changed(args.world, *args.position);
    }

    fn is_pathfindable(
        &self,
        _state: &pumpkin_data::BlockState,
        _computation_type: PathComputationType,
    ) -> bool {
        false
    }
}
