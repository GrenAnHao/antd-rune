//! Ant Design `Data Display` category (all 21 display components).

pub mod avatar_badge;
pub mod calendar;
pub mod calendar_carousel;
pub mod card;
pub mod cards_stats;
pub mod carousel;
pub mod collapse;
pub mod collapse_desc;
pub mod image;
pub mod list_listy;
pub mod list_table;
pub mod popover;
pub mod popups_tour;
pub mod qrcode;
pub mod segmented_timeline;
pub mod table;
pub mod table_column;
pub mod table_filter;
pub mod tag;
pub mod tag_badge_avatar;
pub mod tooltip;
pub mod tour;
pub mod tree;

pub use avatar_badge::{
    Avatar, AvatarGroup, AvatarShape, AvatarSize, Badge, BadgeRibbon, BadgeSize, BadgeStatus,
    RibbonPlacement,
};
pub use calendar::{Calendar, CalendarMode};
pub use card::{Card, CardMeta, CardTab, CardType};
pub use carousel::{Carousel, CarouselPart, DotPosition};
pub use collapse::{
    Collapse, CollapsePanel, CollapsePart, CollapsibleType, ExpandIconPlacement,
};
pub use collapse_desc::{
    Countdown, DescriptionItem, Descriptions, DescriptionsLayout, Empty, Statistic,
    format_statistic_number,
};
pub use image::AntImage;
pub use list_listy::{List, ListItem, ListLayout, Listy};
pub use popover::{Popover, PopoverPart, PopoverTrigger};
pub use qrcode::{QrCode, QrErrorLevel, QrStatus, encode_qr_matrix};
pub use segmented_timeline::{
    Segmented, SegmentedOption, SegmentedPart, SegmentedShape, Timeline, TimelineColor,
    TimelineItem, TimelineMode,
};
pub use table::{ColumnWidth, SortOrder, Table, TableColumn, TableFilterOption};
pub use tag::{CheckableTag, Tag, TagColor, TagVariant};
pub use tooltip::{Tooltip, TooltipGroup, TooltipPart, TooltipTrigger};
pub use tour::{ActionsRenderInfo, Tour, TourGap, TourPart, TourStep, TourType};
pub use tree::{
    Tree, TreeNode, collect_leaf_keys, compute_node_check_state, toggle_tree_node_checked,
};

#[cfg(test)]
mod tests;
