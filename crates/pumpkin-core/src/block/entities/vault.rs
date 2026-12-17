use super::BlockEntity;
use pumpkin_nbt::compound::NbtCompound;
use pumpkin_util::math::position::BlockPos;
use rustc_hash::FxHashSet;
use std::sync::Mutex;
use uuid::Uuid;

pub struct VaultBlockEntity {
    pub position: BlockPos,
    pub config: Mutex<Option<NbtCompound>>,
    pub server_data: Mutex<Option<NbtCompound>>,
    pub shared_data: Mutex<Option<NbtCompound>>,
    pub rewarded_players: Mutex<FxHashSet<Uuid>>,
}

impl BlockEntity for VaultBlockEntity {
    fn resource_location(&self) -> &'static str {
        Self::ID
    }

    fn get_position(&self) -> BlockPos {
        self.position
    }

    fn from_nbt(nbt: &pumpkin_nbt::compound::NbtCompound, position: BlockPos) -> Self
    where
        Self: Sized,
    {
        Self {
            position,
            config: Mutex::new(nbt.get_compound("config").cloned()),
            server_data: Mutex::new(nbt.get_compound("server_data").cloned()),
            shared_data: Mutex::new(nbt.get_compound("shared_data").cloned()),
            rewarded_players: Mutex::new(read_rewarded(nbt)),
        }
    }

    fn write_nbt(&self, nbt: &mut NbtCompound) {
        if let Ok(cfg) = self.config.lock()
            && let Some(cfg) = cfg.as_ref()
        {
            nbt.put_compound("config", cfg.clone());
        }
        // Thunder Aces: rewarded players live in vanilla's `server_data.rewarded_players` (UUID int arrays);
        // they were never saved, so every restart let everyone loot every vault again.
        let mut data = self
            .server_data
            .lock()
            .ok()
            .and_then(|d| d.clone())
            .unwrap_or_default();
        let rewarded: Vec<pumpkin_nbt::tag::NbtTag> = self
            .rewarded_players
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .map(|uuid| {
                let (a, b) = uuid.as_u64_pair();
                pumpkin_nbt::tag::NbtTag::IntArray(vec![
                    (a >> 32) as i32,
                    a as i32,
                    (b >> 32) as i32,
                    b as i32,
                ])
            })
            .collect();
        data.put_list("rewarded_players", rewarded);
        nbt.put_compound("server_data", data);
        if let Ok(shared) = self.shared_data.lock()
            && let Some(shared) = shared.as_ref()
        {
            nbt.put_compound("shared_data", shared.clone());
        }
    }

    fn chunk_data_nbt(&self) -> Option<NbtCompound> {
        let mut nbt = NbtCompound::new();
        if let Ok(shared) = self.shared_data.try_lock()
            && let Some(ref shared) = *shared
        {
            nbt.put_compound("shared_data", shared.clone());
        }
        Some(nbt)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

fn read_rewarded(nbt: &NbtCompound) -> FxHashSet<Uuid> {
    let mut set = FxHashSet::default();
    if let Some(list) = nbt
        .get_compound("server_data")
        .and_then(|d| d.get_list("rewarded_players"))
    {
        for tag in list {
            if let pumpkin_nbt::tag::NbtTag::IntArray(v) = tag
                && let [a, b, c, d] = v[..]
            {
                let hi = (u64::from(a as u32) << 32) | u64::from(b as u32);
                let lo = (u64::from(c as u32) << 32) | u64::from(d as u32);
                set.insert(Uuid::from_u64_pair(hi, lo));
            }
        }
    }
    set
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rewarded_players_survive_save() {
        let pos = BlockPos::new(1, 2, 3);
        let vault = VaultBlockEntity::new(pos);
        let id = Uuid::from_u128(0x1234_5678_9abc_def0_0fed_cba9_8765_4321);
        vault.mark_rewarded(id);
        let mut nbt = NbtCompound::new();
        vault.write_nbt(&mut nbt);
        let loaded = VaultBlockEntity::from_nbt(&nbt, pos);
        assert!(loaded.has_rewarded(&id));
        assert!(!loaded.has_rewarded(&Uuid::nil()));
    }
}

impl VaultBlockEntity {
    pub const ID: &'static str = "minecraft:vault";

    #[must_use]
    pub fn new(position: BlockPos) -> Self {
        Self {
            position,
            config: Mutex::new(None),
            server_data: Mutex::new(None),
            shared_data: Mutex::new(None),
            rewarded_players: Mutex::new(FxHashSet::default()),
        }
    }

    pub fn has_rewarded(&self, player_id: &Uuid) -> bool {
        self.rewarded_players
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .contains(player_id)
    }

    pub fn mark_rewarded(&self, player_id: Uuid) {
        self.rewarded_players
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .insert(player_id);
    }
}
