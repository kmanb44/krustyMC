use pumpkin_macros::Event;
use pumpkin_util::text::TextComponent;
use uuid::Uuid;

/// Fired when someone logs in, to decide whether there is room for them.

#[derive(Event, Clone)]
pub struct PlayerServerFullCheckEvent {
    pub player_name: String,
    pub player_uuid: Uuid,

    /// Whether they may join; starts as whether there is a free slot.
    pub allowed: bool,

    /// What they are told otherwise.
    pub kick_message: TextComponent,
}
