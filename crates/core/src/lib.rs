//! Everything the shell decides without asking Windows. All of it is unit-tested.
pub mod agents;
pub mod backup;
pub mod bubble;
pub mod calc;
pub mod codes;
pub mod config;
pub mod date;
pub mod edit;
pub mod feeds;
pub mod i18n;
pub mod ics;
pub mod layout;
pub mod looks;
pub mod quickadd;
pub mod release;
pub mod removal;
pub mod search;
pub mod stash;
pub mod store;
pub mod tasks;
pub mod toast;
pub mod tray_menu;
pub mod usage;

pub use smooth_shapes::{color, geom, rect, Rect};

/// What it is called on screen.
pub const NAME: &str = "A";
/// The name its folder, its registry entries and its version go by, so that settings survive the new name.
pub const APP: &str = "Smooth";
