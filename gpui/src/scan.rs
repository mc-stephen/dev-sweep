//! A small mock scan session.
//!
//! The app ticks this session from its event loop. When the real scanner lands
//! it can implement the same progress shape without changing the screens.

use std::path::PathBuf;

use crate::prefs::display_path;

pub const SCAN_STEPS: usize = 20;

/// Paths shown in the fake scan ticker, relative to the chosen scan folder.
pub const SCAN_SUFFIXES: [&str; 10] = [
    "oss/gpui-experiments/target",
    "work/mobile-wallet-app/build",
    "work/mobile-wallet-app/.dart_tool",
    "work/ecommerce-storefront/node_modules",
    "work/ecommerce-storefront/.next",
    "sandbox/physics-engine/build",
    "sandbox/physics-engine/.cache",
    "work/billing-portal/vendor",
    "sandbox/dart-api-server/.dart_tool",
    "sandbox/dart-api-server/build",
];

#[derive(Debug, Clone, PartialEq)]
pub struct ScanProgress {
    pub progress: f32,
    pub path: String,
    pub complete: bool,
}

pub struct ScanSession {
    folder: PathBuf,
    step: usize,
    path: String,
}

impl ScanSession {
    pub fn new(folder: impl Into<PathBuf>) -> Self {
        let folder = folder.into();
        let path = display_path(&folder);
        Self {
            folder,
            step: 0,
            path,
        }
    }

    pub fn snapshot(&self) -> ScanProgress {
        ScanProgress {
            progress: self.step as f32 / SCAN_STEPS as f32,
            path: self.path.clone(),
            complete: self.step >= SCAN_STEPS,
        }
    }

    /// Advance one tick, returning the shared progress shape.
    pub fn tick(&mut self) -> ScanProgress {
        if self.step < SCAN_STEPS {
            self.step += 1;
            let suffix_index = self.step * (SCAN_SUFFIXES.len() - 1) / SCAN_STEPS;
            self.path = display_path(&self.folder.join(SCAN_SUFFIXES[suffix_index]));
        }
        self.snapshot()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progresses_to_completion() {
        let mut session = ScanSession::new("/tmp/sweep-demo");
        assert_eq!(session.snapshot().progress, 0.0);
        assert!(!session.snapshot().complete);

        for _ in 0..SCAN_STEPS {
            session.tick();
        }

        let done = session.snapshot();
        assert_eq!(done.progress, 1.0);
        assert!(done.complete);
        assert!(done.path.ends_with("build"));
    }
}
