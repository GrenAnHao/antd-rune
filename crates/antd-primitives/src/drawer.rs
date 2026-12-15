//! Drawer edge placement enum shared by `MotionPrimitives::drawer_transition` and `Drawer`.

/// Edge placement for Ant Design `Drawer` (`Right`, `Left`, `Top`, `Bottom`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DrawerPlacement {
    #[default]
    Right,
    Left,
    Top,
    Bottom,
}
