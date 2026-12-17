#[allow(clippy::wildcard_imports)]
use super::*;

use std::sync::{Mutex, PoisonError};

/// The newest command-suggestion request a client is waiting on.
///
/// Suggestions are computed off the packet loop because plugin providers can be
/// slow (e.g. a Bukkit `/give` that lists every item alias); computing them inline
/// stalls the connection until the client times out. At most one worker runs per
/// client, and it always answers the newest request: the client only shows the
/// response whose id matches its latest request, so older ones can be dropped.
#[derive(Default)]
pub struct PendingSuggestion {
    next: Option<(VarInt, String)>,
    running: bool,
}

/// Clears `running` when the worker exits, even by panic, so a failed provider
/// can't leave this client without suggestions for the rest of the session.
struct RunningGuard(Arc<Mutex<PendingSuggestion>>);

impl Drop for RunningGuard {
    fn drop(&mut self) {
        // On a normal exit the loop already cleared `running` under the lock, and a
        // newer worker may own the state by now, so only step in when unwinding.
        if std::thread::panicking() {
            let mut pending = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            pending.running = false;
            pending.next = None;
        }
    }
}

impl JavaClient {
    pub fn handle_command_suggestion(
        &self,
        player: &Arc<Player>,
        packet: &SCommandSuggestion<'_>,
        server: &Arc<Server>,
    ) {
        {
            let mut pending = self
                .pending_suggestion
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            pending.next = Some((packet.id, packet.command.to_owned()));
            if pending.running {
                // The running worker picks this request up when it finishes.
                return;
            }
            pending.running = true;
        };

        let queue = self.pending_suggestion.clone();
        let player = player.clone();
        let server_ref = server.clone();
        server.runtime.spawn_blocking(move || {
            let _guard = RunningGuard(queue.clone());
            loop {
                let next = {
                    let mut pending = queue.lock().unwrap_or_else(PoisonError::into_inner);
                    let next = pending.next.take();
                    // Cleared in the same critical section as the empty check, so a
                    // request queued after this point spawns a new worker.
                    if next.is_none() {
                        pending.running = false;
                    }
                    next
                };
                let Some((id, command)) = next else {
                    break;
                };
                answer_command_suggestion(&player, &server_ref, id, &command);
            }
        });
    }
}

fn answer_command_suggestion(
    player: &Arc<Player>,
    server: &Arc<Server>,
    id: VarInt,
    command: &str,
) {
    let Some(cmd) = command.get(1..) else {
        return;
    };

    let Some((last_word_start, _)) = cmd.char_indices().rfind(|(_, c)| c.is_whitespace()) else {
        return;
    };

    let suggestions = server
        .command_dispatcher
        .load()
        .suggest(cmd, &player.get_command_source(server));

    let response = CCommandSuggestions::new(
        id,
        ((last_word_start + 2) as i32).into(),
        ((cmd.len() - last_word_start - 1) as i32).into(),
        suggestions.into(),
    );

    player.try_send_client_packet(&response);
}
