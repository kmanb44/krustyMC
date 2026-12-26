#[allow(clippy::wildcard_imports)]
use super::*;
use pumpkin_protocol::java::client::play::CommandSuggestion;

impl JavaClient {
    pub fn handle_command_suggestion(
        &self,
        player: &Arc<Player>,
        packet: &SCommandSuggestion<'_>,
        server: &Arc<Server>,
    ) {
        let Some(cmd) = &packet.command.get(1..) else {
            return;
        };

        let Some((last_word_start, _)) = cmd.char_indices().rfind(|(_, c)| c.is_whitespace())
        else {
            return;
        };

        let mut suggestions = server
            .command_dispatcher
            .load()
            .suggest(cmd, &player.get_command_source(server));
        if server
            .plugin_manager
            .has_handlers::<crate::plugin::server::tab_complete::TabCompleteEvent>()
        {
            let mut event = crate::plugin::server::tab_complete::TabCompleteEvent::new(
                packet.command.to_string(),
                suggestions
                    .iter()
                    .map(|found| found.suggestion.clone())
                    .collect(),
            );
            event.player = Some(player.clone());
            event = server.plugin_manager.fire_blocking(server, event);
            if event.cancelled {
                return;
            }
            suggestions = event
                .completions
                .into_iter()
                .map(|text| {
                    let known = suggestions
                        .iter()
                        .position(|found| found.suggestion == text);
                    match known {
                        Some(index) => suggestions.swap_remove(index),
                        None => CommandSuggestion::new(text, None),
                    }
                })
                .collect();
        }

        let response = CCommandSuggestions::new(
            packet.id,
            ((last_word_start + 2) as i32).into(),
            ((cmd.len() - last_word_start - 1) as i32).into(),
            suggestions.into(),
        );

        player.try_send_client_packet(&response);
    }
}
