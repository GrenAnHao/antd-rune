//! Ant Design `Navigation` category (`Anchor`, `Breadcrumb`, `Dropdown`, `Menu`, `Pagination`, `Steps`, `Tabs`).

#[cfg(feature = "navigation")]
pub mod anchor;
#[cfg(feature = "navigation")]
mod anchor_spy;
#[cfg(feature = "navigation")]
pub mod breadcrumb;
#[cfg(feature = "navigation")]
pub mod dropdown;
#[cfg(feature = "navigation")]
mod dropdown_menu;
#[cfg(feature = "navigation")]
mod dropdown_popup;
#[cfg(feature = "navigation")]
pub mod menu;
#[cfg(feature = "navigation")]
mod menu_horiz;
#[cfg(feature = "navigation")]
mod menu_inline;
#[cfg(feature = "navigation")]
mod menu_model;
#[cfg(feature = "navigation")]
mod menu_popup;
pub mod pagination;
#[cfg(feature = "navigation")]
pub mod steps;
#[cfg(feature = "navigation")]
pub mod tabs;
#[cfg(all(test, feature = "navigation"))]
mod tests;

#[cfg(feature = "navigation")]
pub use anchor::{Anchor, AnchorDirection, AnchorLink, AnchorPart};
#[cfg(feature = "navigation")]
pub use breadcrumb::{Breadcrumb, BreadcrumbItem, BreadcrumbPart};
#[cfg(feature = "navigation")]
pub use dropdown::{
    Dropdown, DropdownButton, DropdownItem, DropdownOpenSource, DropdownPart, DropdownPopupRenderFn,
    DropdownTrigger,
};
#[cfg(feature = "navigation")]
pub use menu::{Menu, MenuItem, MenuMode, MenuPart, MenuTheme, MenuTooltip, MenuTriggerAction};
pub use pagination::{
    ItemRenderFn, PageChangeHandler, PageSizeChangeHandler, PageToken, Pagination, PaginationAlign,
    PaginationPart, TotalRenderFn, compute_page_tokens,
};
#[cfg(feature = "navigation")]
pub use steps::{
    DisplayStep, StepItem, StepStatus, Steps, StepsDirection, StepsPart, StepsStyle,
    StepsStyleInfo, StepsStyles, StepsTitlePlacement, StepsVariant, compute_display_steps,
};
#[cfg(feature = "navigation")]
pub use tabs::{TabIndicatorAlign, TabPane, TabPosition, Tabs, TabsBarContext, TabsPart, TabsType};
