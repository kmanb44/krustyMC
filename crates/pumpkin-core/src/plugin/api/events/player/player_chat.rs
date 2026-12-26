use pumpkin_macros::{Event, cancellable};
use pumpkin_util::text::TextComponent;
use std::sync::Arc;

use crate::entity::player::Player;

use super::PlayerEvent;

/// An event that occurs when a player sends a chat message.
///
/// This event contains information about the sender, message, and recipients.
#[cancellable]
#[derive(Event, Clone)]
pub struct PlayerChatEvent {
    /// The player who sent the message.
    pub player: Arc<Player>,

    /// The message being sent.
    pub message: String,

    /// The players who get the message: everyone online, unless a plugin changes the list.
    pub recipients: Vec<Arc<Player>>,

    /// The Bukkit format string a plugin set, such as `<%1$s> %2$s`. Only plugins read it.
    pub format: Option<String>,

    /// The whole line as a plugin wants it shown. Replaces the format of the server's config.
    pub rendered: Option<TextComponent>,

    /// The optional 256-byte cryptographic signature of the message.
    pub signature: Option<Vec<u8>>,
}

impl PlayerChatEvent {
    /// Creates a new instance of `PlayerChatEvent`.
    ///
    /// # Arguments
    /// - `player`: A reference to the player sending the message.
    /// - `message`: The message being sent.
    /// - `recipients`: The players who get the message.
    /// - `signature`: The optional cryptographic signature of the message.
    ///
    /// # Returns
    /// A new instance of `PlayerChatEvent`.
    pub const fn new(
        player: Arc<Player>,
        message: String,
        recipients: Vec<Arc<Player>>,
        signature: Option<Vec<u8>>,
    ) -> Self {
        Self {
            player,
            message,
            recipients,
            format: None,
            rendered: None,
            signature,
            cancelled: false,
        }
    }
}

impl PlayerEvent for PlayerChatEvent {
    fn get_player(&self) -> &Arc<Player> {
        &self.player
    }
}
