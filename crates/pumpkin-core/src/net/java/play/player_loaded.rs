#[allow(clippy::wildcard_imports)]
use super::*;

impl JavaClient {
    pub fn handle_player_loaded(player: &Player) {
        player.set_client_loaded(true);
        let _ =
            crate::plugin::api::events::small::Small::ClientLoaded.ask(&player.world(), |event| {
                event.entity = Some(player.entity_id());
            });
    }
}
