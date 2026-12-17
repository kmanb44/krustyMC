#[allow(clippy::wildcard_imports)]
use super::*;

impl JavaClient {
    pub fn handle_close_container(&self, player: &Arc<Player>, window_id: i32) {
        // A late close for a window the server already replaced (spam-clicking from one container to
        // another) must not close the new one. Plugin menus leave Pumpkin's player screen current, so
        // their closes still go through.
        let open_id = {
            let handler = player
                .current_screen_handler
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone();
            let handler = handler
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            (!handler
                .as_any()
                .is::<pumpkin_inventory::player::player_screen_handler::PlayerScreenHandler>())
            .then(|| i32::from(handler.sync_id()))
        };
        if open_id.is_some_and(|id| id != window_id) {
            return;
        }
        player.on_handled_screen_closed();
    }
}
