//! Ordered overlay stacking (`popups` -> `modals` -> `notifications` -> `messages`).

use rune::El;

/// Collects out-of-flow overlays in 4 Ant Design z-index tiers so popups, modals,
/// notifications, and global messages always composite cleanly above the main layout.
#[derive(Default)]
pub struct OverlayLayer {
    pub popups: Vec<El>,
    pub modals: Vec<El>,
    pub notifications: Vec<El>,
    pub messages: Vec<El>,
}

impl OverlayLayer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push_popup(&mut self, el: El) {
        self.popups.push(el);
    }

    pub fn push_modal(&mut self, el: El) {
        self.modals.push(el);
    }

    pub fn push_notification(&mut self, el: El) {
        self.notifications.push(el);
    }

    pub fn push_message(&mut self, el: El) {
        self.messages.push(el);
    }

    /// Flattens all 4 overlay tiers in paint & hit order.
    pub fn into_elements(self) -> Vec<El> {
        let cap = self.popups.len() + self.modals.len() + self.notifications.len() + self.messages.len();
        let mut out = Vec::with_capacity(cap);
        out.extend(self.popups);
        out.extend(self.modals);
        out.extend(self.notifications);
        out.extend(self.messages);
        out
    }
}
