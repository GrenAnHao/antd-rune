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
    Avatar, AvatarGroup, AvatarPart, AvatarShape, AvatarSize, Badge, BadgePart, BadgeRibbon,
    BadgeSize, BadgeStatus, RibbonPlacement, parse_css_color,
};
pub use calendar::{Calendar, CalendarHeaderCtx, CalendarMode, CalendarPart, iso_week_number};
pub use card::{Card, CardGrid, CardMeta, CardPart, CardTab, CardType};
pub use carousel::{Carousel, CarouselPart, DotPosition};
pub use collapse::{
    Collapse, CollapsePanel, CollapsePart, CollapsibleType, ExpandIconPlacement,
};
pub use collapse_desc::{
    Countdown, DescriptionItem, DescriptionSpan, Descriptions, DescriptionsLayout,
    DescriptionsPart, Empty, EmptyPart, Statistic, StatisticPart, format_statistic_number,
};
pub use image::{
    AntImage, ImageCoverPlacement, ImageGroupUiState, ImagePart, ImagePlaceholder, ImagePreviewCtx,
    ImagePreviewGroup, ImageRenderFn, ImageTransform, PreviewImageItem,
};
pub use list_listy::{
    List, ListGrid, ListItem, ListLayout, ListPart, ListReorderHandler, Listy, ListyGroupSpec,
    ListyPart, array_move,
};
pub use popover::{Popover, PopoverPart, PopoverTrigger};
pub use qrcode::{
    QrCode, QrCodePart, QrErrorLevel, QrStatus, QrStatusInfo, QrStatusRenderFn, QrType,
    encode_qr_matrix, encode_qr_matrix_with_level, qr_svg_markup,
};
pub use segmented_timeline::{
    Segmented, SegmentedOption, SegmentedPart, SegmentedShape, Timeline, TimelineColor,
    TimelineItem, TimelineMode, TimelineOrientation, TimelinePart, TimelineTitleSpan,
    TimelineVariant,
};
pub use table::{
    ColumnWidth, SortOrder, TABLE_EXPAND_COLUMN, TABLE_SELECTION_COLUMN, Table, TableCellSpan,
    TableColumn, TableColumnDefaults, TableExpandIconProps, TableExpandable,
    TableFilterDropdownCtx, TableFilterMode, TableFilterOption, TableFixed, TablePaginationConfig,
    TablePaginationPosition, TablePart, TableRowSelection, TableSelectionItem,
    TableSelectionItemKind, TableSelectionType, TableSortState, TableSorterTooltipMode,
    TableSticky, TableSummaryCell, TableSummaryFixed, TableSummaryRow,
    reset_table_filters_in_store,
};
pub use tag::{CheckableTag, Tag, TagColor, TagGroup, TagGroupItem, TagPart, TagVariant};
pub use tooltip::{Tooltip, TooltipGroup, TooltipPart, TooltipTrigger};
pub use tour::{ActionsRenderInfo, Tour, TourGap, TourPart, TourStep, TourType};
pub use tree::{
    DirectoryTree, Tree, TreeAllowDrop, TreeDragInfo, TreeDropInfo, TreeDropPosition,
    TreeExpandAction, TreeNode, TreePart, TreeScrollAlign, apply_tree_drop, collect_leaf_keys,
    collect_search_expand_keys, compute_node_check_state, insert_tree_node_children,
    is_tree_descendant, toggle_tree_node_checked, toggle_tree_node_checked_strict,
};

#[cfg(test)]
mod tests;
