#[allow(clippy::wildcard_imports)]
use super::*;

impl PendingConnection {
    /// Registries and tags are sent in the 26.3 format; for older clients the multiversion
    /// plugin rewrites them in `JavaConnectionPacketSentEvent`.
    pub async fn handle_known_packs(&mut self, server: &Arc<Server>) {
        let version = CURRENT_MC_VERSION;
        let synced = server.datapack_manager.get_all_synced_registries();
        for reg in &synced {
            self.send_packet_now(&CRegistryData::new(&reg.registry_id, &reg.registry_entries))
                .await;
        }
        let mut tags = Vec::new();
        for &key in pumpkin_data::tag::RegistryKey::NETWORK_KEYS {
            if pumpkin_data::tag::get_registry_key_tags(version, key)
                .is_some_and(|map| !map.is_empty())
            {
                tags.push(key);
            }
        }
        self.send_packet_now(&CUpdateTags::new(&tags)).await;
        // The last moment before the player enters the world.
        // shortcut: a client that is sent a resource pack answers first; plugins can't hold it here for long.
        let asked =
            crate::plugin::api::events::small::Small::Configure.ask_server(server, |event| {
                if let Some(profile) = &self.gameprofile {
                    event.name = format!("{} {}", profile.id, profile.name);
                }
                event.text = self.address.to_string();
                if let Some(config) = &self.config {
                    event.value = i32::from(config.view_distance.get());
                    event.name = format!("{} {}", event.name, config.locale);
                }
            });
        if let Some(refused) = asked.filter(|event| event.flag) {
            self.kick(
                serde_json::from_str(&refused.text)
                    .unwrap_or_else(|_| TextComponent::text("Disconnected")),
            )
            .await;
            return;
        }
        self.finish_config_sent = true;
        self.send_packet_now(&CFinishConfig).await;
    }
}
