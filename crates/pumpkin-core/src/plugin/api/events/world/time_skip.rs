use pumpkin_macros::{Event, cancellable};

/// An event that occurs when world time is skipped.
#[cancellable]
#[derive(Event, Clone)]
pub struct TimeSkipEvent {
    /// Ticks skipped.
    pub skip_amount: i64,

    /// The world whose time it is.
    pub world: uuid::Uuid,

    /// Bukkit `SkipReason` name.
    pub reason: &'static str,
}

impl TimeSkipEvent {
    #[must_use]
    pub const fn new(skip_amount: i64) -> Self {
        Self {
            skip_amount,
            world: uuid::Uuid::nil(),
            reason: "CUSTOM",
            cancelled: false,
        }
    }
}
