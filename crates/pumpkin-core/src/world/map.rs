use crate::entity::player::Player;
use dashmap::DashMap;
use pumpkin_data::dimension::Dimension;
use pumpkin_nbt::{compound::NbtCompound, tag::NbtTag};
use pumpkin_protocol::{
    codec::var_int::VarInt,
    java::client::play::{CMapItemData, MapIcon, MapPatch},
};
use pumpkin_util::math::{position::BlockPos, vector2::Vector2};
use pumpkin_util::text::TextComponent;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub struct MapManager {
    pub maps: DashMap<i32, Arc<Mutex<MapData>>>,
    /// Thunder Aces: maps were memory-only and went blank on every restart. They are kept in
    /// `<world>/data/minecraft/maps/map_<id>.dat` and loaded on first use.
    folder: Option<PathBuf>,
}

impl Default for MapManager {
    fn default() -> Self {
        Self::new()
    }
}

impl MapManager {
    #[must_use]
    pub fn new() -> Self {
        Self {
            maps: DashMap::new(),
            folder: None,
        }
    }

    #[must_use]
    pub fn with_world_folder(world: PathBuf) -> Self {
        Self {
            maps: DashMap::new(),
            folder: Some(world.join("data").join("minecraft").join("maps")),
        }
    }

    fn map_path(&self, id: i32) -> Option<PathBuf> {
        self.folder
            .as_ref()
            .map(|f| f.join(format!("map_{id}.dat")))
    }

    #[must_use]
    pub fn get_map(&self, id: i32) -> Option<Arc<Mutex<MapData>>> {
        if let Some(map) = self.maps.get(&id) {
            return Some(map.clone());
        }
        let file = std::fs::File::open(self.map_path(id)?).ok()?;
        let nbt = match pumpkin_nbt::nbt_compress::read_gzip_compound_tag(file) {
            Ok(nbt) => nbt,
            Err(err) => {
                tracing::warn!("Failed to read map {id}: {err}");
                return None;
            }
        };
        let data = MapData::from_nbt(nbt.get_compound("data").unwrap_or(&nbt))?;
        Some(
            self.maps
                .entry(id)
                .or_insert_with(|| Arc::new(Mutex::new(data)))
                .clone(),
        )
    }

    /// Writes every map changed since the last save.
    pub fn save_changed(&self) {
        let Some(folder) = &self.folder else {
            return;
        };
        // Collect first so no file I/O happens while the map table is locked.
        let changed: Vec<(i32, Arc<Mutex<MapData>>, NbtCompound)> = self
            .maps
            .iter()
            .filter_map(|entry| {
                let mut map = entry
                    .value()
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                if !map.needs_save {
                    return None;
                }
                map.needs_save = false;
                Some((*entry.key(), entry.value().clone(), map.to_nbt()))
            })
            .collect();
        for (id, map, nbt) in changed {
            let mut root = NbtCompound::new();
            root.put_compound("data", nbt);
            let path = folder.join(format!("map_{id}.dat"));
            let result = std::fs::create_dir_all(folder)
                .and_then(|()| std::fs::File::create(&path))
                .map_err(|e| e.to_string())
                .and_then(|file| {
                    pumpkin_nbt::nbt_compress::write_gzip_compound_tag(
                        root,
                        std::io::BufWriter::new(file),
                    )
                    .map_err(|e| e.to_string())
                });
            if let Err(err) = result {
                map.lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .needs_save = true;
                tracing::warn!("Failed to save map {id}: {err}");
            }
        }
    }

    #[must_use]
    pub fn create_map(
        &self,
        id: i32,
        dimension: Dimension,
        x: i32,
        z: i32,
        scale: i8,
    ) -> Arc<Mutex<MapData>> {
        let map = Arc::new(Mutex::new(MapData::new(dimension, x, z, scale)));
        self.maps.insert(id, map.clone());
        map
    }
}

pub struct MapData {
    pub scale: i8,
    pub locked: bool,
    pub dimension: Dimension,
    pub center_x: i32,
    pub center_z: i32,
    pub colors: Box<[u8; 128 * 128]>,
    pub decorations: Vec<MapDecoration>,
    /// Players who have the current colors, by entity id; emptied when a color changes.
    pub synced_players: HashSet<i32>,
    pub fully_updated: bool,
    pub needs_save: bool,
}

impl MapData {
    #[must_use]
    pub fn new(dimension: Dimension, x: i32, z: i32, scale: i8) -> Self {
        Self {
            scale,
            locked: false,
            dimension,
            center_x: x,
            center_z: z,
            colors: Box::new([0; 128 * 128]),
            decorations: Vec::new(),
            synced_players: HashSet::new(),
            fully_updated: false,
            needs_save: true,
        }
    }

    /// By name: added worlds share the id of the dimension they copy.
    #[must_use]
    pub fn is_of(&self, dimension: &Dimension) -> bool {
        self.dimension.minecraft_name == dimension.minecraft_name
    }

    /// Vanilla `MapItemSavedData.createFresh`: maps of one scale lie side by side on a grid.
    #[must_use]
    pub const fn grid_center(coordinate: i32, scale: i8) -> i32 {
        let size = 128 << scale;
        (coordinate + 64).div_euclid(size) * size + size / 2 - 64
    }

    #[must_use]
    pub fn to_nbt(&self) -> NbtCompound {
        let mut nbt = NbtCompound::new();
        nbt.put_string("dimension", self.dimension.minecraft_name.to_string());
        nbt.put_int("xCenter", self.center_x);
        nbt.put_int("zCenter", self.center_z);
        nbt.put_byte("scale", self.scale);
        nbt.put_bool("locked", self.locked);
        nbt.put(
            "colors",
            NbtTag::ByteArray(self.colors.iter().map(|&c| c as i8).collect()),
        );
        let decorations = self
            .decorations
            .iter()
            .map(|d| {
                let mut c = NbtCompound::new();
                c.put_int("type", d.icon_type);
                c.put_byte("x", d.x);
                c.put_byte("z", d.z);
                c.put_byte("rot", d.direction);
                if let Some(name) = &d.display_name {
                    c.put_string("name", name.clone());
                }
                NbtTag::Compound(c)
            })
            .collect();
        nbt.put_list("decorations", decorations);
        nbt
    }

    #[must_use]
    pub fn from_nbt(nbt: &NbtCompound) -> Option<Self> {
        let dimension = crate::world::dimension_by_name(nbt.get_string("dimension")?)?.clone();
        let mut map = Self::new(
            dimension,
            nbt.get_int("xCenter")?,
            nbt.get_int("zCenter")?,
            nbt.get_byte("scale").unwrap_or(0),
        );
        map.locked = nbt.get_bool("locked").unwrap_or(false);
        if let Some(colors) = nbt.get_byte_array("colors")
            && colors.len() == 128 * 128
        {
            for (dst, &src) in map.colors.iter_mut().zip(colors) {
                *dst = src as u8;
            }
            map.fully_updated = true;
        }
        for tag in nbt.get_list("decorations").unwrap_or(&[]) {
            if let NbtTag::Compound(c) = tag {
                map.decorations.push(MapDecoration {
                    icon_type: c.get_int("type").unwrap_or(0),
                    x: c.get_byte("x").unwrap_or(0),
                    z: c.get_byte("z").unwrap_or(0),
                    direction: c.get_byte("rot").unwrap_or(8),
                    display_name: c.get_string("name").map(str::to_string),
                });
            }
        }
        map.needs_save = false;
        Some(map)
    }

    /// Sends the map with `icons` in front of its own, and the colors if `player` lacks them.
    pub fn send_to(&mut self, map_id: i32, player: &Player, mut icons: Vec<MapIcon>) {
        icons.extend(self.decorations.iter().map(|decoration| {
            MapIcon {
                icon_type: VarInt(decoration.icon_type),
                x: decoration.x,
                z: decoration.z,
                direction: decoration.direction,
                display_name: decoration
                    .display_name
                    .as_ref()
                    .map(|name| TextComponent::text(name.clone())),
            }
        }));
        let data = self
            .synced_players
            .insert(player.entity_id())
            .then(|| MapPatch {
                columns: 128,
                rows: 128,
                x: 0,
                z: 0,
                data: &*self.colors,
            });
        player.try_send_client_packet(&CMapItemData {
            map_id: VarInt(map_id),
            scale: self.scale,
            tracking_position: true,
            locked: self.locked,
            icons: Some(&icons),
            data,
        });
    }

    pub fn set_color(&mut self, x: usize, z: usize, color: u8) {
        if x < 128 && z < 128 {
            let idx = z * 128 + x;
            if self.colors[idx] != color {
                self.colors[idx] = color;
                self.synced_players.clear();
                self.needs_save = true;
            }
        }
    }

    pub fn update(&mut self, player: &Player) {
        let world = player.world();
        if !self.is_of(&world.dimension) {
            return;
        }
        let scale = 1 << self.scale;
        let center_x = self.center_x;
        let center_z = self.center_z;

        let player_pos = player.position();
        let player_x = player_pos.x as i32;
        let player_z = player_pos.z as i32;

        let start_img_x = ((player_x - center_x) / scale + 64).clamp(0, 127) as usize;
        let start_img_z = ((player_z - center_z) / scale + 64).clamp(0, 127) as usize;

        let radius = 16;
        let (range_x, range_z) = if self.fully_updated {
            (
                (start_img_x.saturating_sub(radius))..(start_img_x + radius).min(128),
                (start_img_z.saturating_sub(radius))..(start_img_z + radius).min(128),
            )
        } else {
            self.fully_updated = true;
            (0..128, 0..128)
        };

        for img_x in range_x {
            let mut prev_y = -1;
            for img_z in range_z.clone() {
                let world_x = (img_x as i32 - 64) * scale + center_x;
                let world_z = (img_z as i32 - 64) * scale + center_z;

                if !world
                    .level
                    .is_chunk_loaded(&Vector2::new(world_x >> 4, world_z >> 4))
                {
                    prev_y = -1;
                    continue;
                }

                let top_y = world.get_top_block(Vector2::new(world_x, world_z));
                let block = world.get_block(&BlockPos::new(world_x, top_y, world_z));

                let color_base = block.map_color;

                let mut brightness = 2; // Normal
                if prev_y != -1 {
                    if top_y > prev_y {
                        brightness = 3; // High
                    } else if top_y < prev_y {
                        brightness = 1; // Low
                    }
                }
                prev_y = top_y;

                let color = color_base * 4 + brightness;
                self.set_color(img_x, img_z, color);
            }
        }
    }
}

#[derive(Clone)]
pub struct MapDecoration {
    pub icon_type: i32,
    pub x: i8,
    pub z: i8,
    pub direction: i8,
    pub display_name: Option<String>,
}

/// Resolves `minecraft:map_post_processing` (`MapItem.onCraftedPostProcess`) on a crafted map stack.
pub fn resolve_map_post_processing(
    stack: &mut pumpkin_data::item_stack::ItemStack,
    server: &crate::server::Server,
) -> bool {
    use pumpkin_data::data_component::DataComponent;
    use pumpkin_data::data_component_impl::{MapIdImpl, MapPostProcessing, MapPostProcessingImpl};

    let Some(post) = stack
        .get_data_component::<MapPostProcessingImpl>()
        .and_then(|p| p.processing)
    else {
        return false;
    };
    let Some(orig_id) = stack.get_data_component::<MapIdImpl>().map(|m| m.id) else {
        return false;
    };
    let Some(orig_arc) = server.map_manager.get_map(orig_id) else {
        return false;
    };
    let Ok(orig) = orig_arc.try_lock() else {
        return false;
    };
    let new_id = server.next_map_id();
    match post {
        MapPostProcessing::Scale => {
            let new_scale = (orig.scale + 1).min(4);
            let _ = server.map_manager.create_map(
                new_id,
                orig.dimension.clone(),
                MapData::grid_center(orig.center_x, new_scale),
                MapData::grid_center(orig.center_z, new_scale),
                new_scale,
            );
        }
        MapPostProcessing::Lock => {
            let new_arc = server.map_manager.create_map(
                new_id,
                orig.dimension.clone(),
                orig.center_x,
                orig.center_z,
                orig.scale,
            );
            if let Ok(mut new_map) = new_arc.try_lock() {
                new_map.locked = true;
                *new_map.colors = *orig.colors;
                new_map.decorations.clone_from(&orig.decorations);
            }
        }
    }
    stack
        .patch
        .retain(|(id, _)| *id != DataComponent::MapPostProcessing);
    stack.set_data_component(MapIdImpl { id: new_id });
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_lie_on_a_grid() {
        assert_eq!(MapData::grid_center(0, 0), 0);
        assert_eq!(MapData::grid_center(63, 0), 0);
        assert_eq!(MapData::grid_center(64, 0), 128);
        assert_eq!(MapData::grid_center(-65, 0), -128);
        assert_eq!(MapData::grid_center(0, 1), 64);
        assert_eq!(MapData::grid_center(-100, 4), -1088);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_map_draws_only_loaded_chunks_of_its_own_dimension()
    -> Result<(), Box<dyn std::error::Error>> {
        use crate::entity::ai::test_support;
        use pumpkin_world::chunk::ChunkData;

        let folder = tempfile::tempdir()?;
        let server = test_support::server(&folder).await?;
        let world = server.get_world_from_dimension(&Dimension::OVERWORLD);
        world
            .level
            .loaded_chunks
            .insert(Vector2::new(0, 0), ChunkData::empty_sync(0, 0));
        let (player, _peer) = test_support::java_sound_recipient(&server, &world, "Mapper")?;

        let added = Dimension {
            minecraft_name: "minecraft:spawn",
            ..Dimension::OVERWORLD
        };
        for other in [Dimension::THE_NETHER, added] {
            let mut map = MapData::new(other, 0, 0, 0);
            map.colors.fill(99);
            map.update(&player);
            assert!(map.colors.iter().all(|&color| color == 99));
        }

        let mut map = MapData::new(Dimension::OVERWORLD, 0, 0, 0);
        map.colors.fill(99);
        map.update(&player);
        // Pixel (64, 64) is block 0, 0: only chunk 0, 0 is loaded.
        assert_ne!(map.colors[64 * 128 + 64], 99);
        assert_eq!(map.colors[64 * 128 + 63], 99);
        assert_eq!(map.colors[64 * 128 + 80], 99);
        world.level.shutdown().await;
        Ok(())
    }

    #[test]
    fn map_nbt_round_trip() {
        let mut map = MapData::new(Dimension::OVERWORLD, 100, -200, 2);
        map.colors[5] = 200;
        map.decorations.push(MapDecoration {
            icon_type: 9,
            x: 0,
            z: 0,
            direction: 8,
            display_name: None,
        });
        let back = MapData::from_nbt(&map.to_nbt()).expect("round trip");
        assert_eq!((back.center_x, back.center_z, back.scale), (100, -200, 2));
        assert_eq!(back.colors[5], 200);
        assert_eq!(back.decorations.len(), 1);
        assert!(!back.needs_save);
    }
}
