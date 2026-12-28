//! GUI-only page state. Project data types live in `crate::data`.

pub use crate::data::{Eco, EcoFilter, FolderFilter, Project, StrategyKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Scan,
    Projects,
    Settings,
}
