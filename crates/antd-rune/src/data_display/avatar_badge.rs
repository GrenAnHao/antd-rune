//! Re-exports for `Avatar`, `AvatarGroup`, `Badge`, and `BadgeRibbon` (`Data Display`).

#[path = "avatar.rs"]
pub mod avatar;
#[path = "badge.rs"]
pub mod badge;

pub use avatar::{Avatar, AvatarGroup, AvatarPart, AvatarShape, AvatarSize};
pub use badge::{Badge, BadgePart, BadgeRibbon, BadgeSize, BadgeStatus, RibbonPlacement, parse_css_color};
