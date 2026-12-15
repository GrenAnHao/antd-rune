//! Ant Design `Navigation` category (`Anchor`, `Breadcrumb`, `Dropdown`, `Menu`, `Pagination`, `Steps`, `Tabs`).

pub mod anchor;
mod anchor_spy;
pub mod breadcrumb;
pub mod dropdown;
mod dropdown_menu;
mod dropdown_popup;
pub mod menu;
mod menu_horiz;
mod menu_inline;
mod menu_model;
mod menu_popup;
pub mod pagination;
pub mod steps;
pub mod tabs;
#[cfg(test)]
mod tests;

pub use anchor::{Anchor, AnchorDirection, AnchorLink};
pub use breadcrumb::{Breadcrumb, BreadcrumbItem};
pub use dropdown::{Dropdown, DropdownButton, DropdownItem, DropdownOpenSource, DropdownTrigger};
pub use menu::{Menu, MenuItem, MenuMode, MenuTheme, MenuTooltip, MenuTriggerAction};
pub use pagination::{
    PageChangeHandler, PageSizeChangeHandler, PageToken, Pagination, PaginationAlign,
    TotalRenderFn, compute_page_tokens,
};
pub use steps::{
    DisplayStep, StepItem, StepStatus, Steps, StepsDirection, StepsStyle, StepsStyleInfo,
    StepsStyles, StepsTitlePlacement, StepsVariant, compute_display_steps,
};
pub use tabs::{TabIndicatorAlign, TabPane, TabPosition, Tabs, TabsType};
