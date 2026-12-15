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

pub use anchor::{Anchor, AnchorDirection, AnchorLink, AnchorPart};
pub use breadcrumb::{Breadcrumb, BreadcrumbItem, BreadcrumbPart};
pub use dropdown::{
    Dropdown, DropdownButton, DropdownItem, DropdownOpenSource, DropdownPart, DropdownPopupRenderFn,
    DropdownTrigger,
};
pub use menu::{Menu, MenuItem, MenuMode, MenuPart, MenuTheme, MenuTooltip, MenuTriggerAction};
pub use pagination::{
    ItemRenderFn, PageChangeHandler, PageSizeChangeHandler, PageToken, Pagination, PaginationAlign,
    PaginationPart, TotalRenderFn, compute_page_tokens,
};
pub use steps::{
    DisplayStep, StepItem, StepStatus, Steps, StepsDirection, StepsPart, StepsStyle,
    StepsStyleInfo, StepsStyles, StepsTitlePlacement, StepsVariant, compute_display_steps,
};
pub use tabs::{TabIndicatorAlign, TabPane, TabPosition, Tabs, TabsBarContext, TabsPart, TabsType};
