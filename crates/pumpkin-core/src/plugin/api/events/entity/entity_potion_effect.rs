use pumpkin_macros::{Event, cancellable};

/// An event that occurs when a potion status effect is applied to an entity.
#[cancellable]
#[derive(Event, Clone)]
pub struct EntityPotionEffectEvent {
    /// The ID of the entity.
    pub entity_id: i32,
    /// Effect name.
    pub effect_name: String,
    /// Duration in ticks.
    pub duration: i32,
    /// Amplifier.
    pub amplifier: u8,

    /// The effect it had.
    pub old: Option<pumpkin_data::potion::Effect>,

    /// The effect it would get.
    pub new: Option<pumpkin_data::potion::Effect>,

    /// Bukkit `EntityPotionEffectEvent.Cause` name.
    pub cause: &'static str,

    /// The entity that gave it.
    pub source_id: Option<i32>,

    /// Whether all effects are taken away.
    pub clearing: bool,

    /// Whether the new effect replaces the old one; plugins may change it.
    pub override_effect: bool,
}

impl EntityPotionEffectEvent {
    #[must_use]
    #[expect(clippy::too_many_arguments)]
    pub const fn new(
        entity_id: i32,
        effect_name: String,
        duration: i32,
        amplifier: u8,
        old: Option<pumpkin_data::potion::Effect>,
        new_effect: Option<pumpkin_data::potion::Effect>,
        cause: &'static str,
        source_id: Option<i32>,
        clearing: bool,
        override_effect: bool,
    ) -> Self {
        Self {
            entity_id,
            effect_name,
            duration,
            amplifier,
            old,
            new: new_effect,
            cause,
            source_id,
            clearing,
            override_effect,
            cancelled: false,
        }
    }
}
