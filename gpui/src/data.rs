//! Domain data, filters, and the mock project catalog.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FolderFilter {
    All,
    Work,
    Oss,
    Sandbox,
}

impl FolderFilter {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All Scanned Folders",
            Self::Work => "~/Developer/work",
            Self::Oss => "~/Developer/oss",
            Self::Sandbox => "~/sandbox",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Work => "work",
            Self::Oss => "oss",
            Self::Sandbox => "sandbox",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::All => Self::Work,
            Self::Work => Self::Oss,
            Self::Oss => Self::Sandbox,
            Self::Sandbox => Self::All,
        }
    }

    pub fn matches(self, folder: FolderFilter) -> bool {
        self == Self::All || self == folder
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EcoFilter {
    All,
    Rust,
    Node,
    Flutter,
    Laravel,
    Cpp,
}

impl EcoFilter {
    pub const ALL: [EcoFilter; 6] = [
        Self::All,
        Self::Rust,
        Self::Node,
        Self::Flutter,
        Self::Laravel,
        Self::Cpp,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Rust => "Rust",
            Self::Node => "Node / Bun",
            Self::Flutter => "Flutter / Dart",
            Self::Laravel => "Laravel",
            Self::Cpp => "C / C++",
        }
    }

    pub fn count(self, projects: &[Project]) -> usize {
        projects
            .iter()
            .filter(|project| self.matches(project.eco.group()))
            .count()
    }

    pub fn matches(self, group: EcoFilter) -> bool {
        self == Self::All || self == group
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Eco {
    Rust,
    Node,
    Flutter,
    Dart,
    Laravel,
    Cpp,
}

impl Eco {
    pub fn badge(self) -> &'static str {
        match self {
            Self::Rust => "RS",
            Self::Node => "JS",
            Self::Flutter => "FL",
            Self::Dart => "DT",
            Self::Laravel => "PHP",
            Self::Cpp => "C++",
        }
    }

    pub fn group(self) -> EcoFilter {
        match self {
            Self::Rust => EcoFilter::Rust,
            Self::Node => EcoFilter::Node,
            Self::Flutter | Self::Dart => EcoFilter::Flutter,
            Self::Laravel => EcoFilter::Laravel,
            Self::Cpp => EcoFilter::Cpp,
        }
    }

    /// Base color for ecosystem badges.
    pub fn hex(self) -> u32 {
        match self {
            Self::Rust => 0xF97316,
            Self::Node => 0x22C55E,
            Self::Flutter => 0x38BDF8,
            Self::Dart => 0x2DD4BF,
            Self::Laravel => 0xFB7185,
            Self::Cpp => 0xC084FC,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrategyKind {
    Cli,
    Manual,
    Warn,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Artifact {
    pub name: String,
    pub size_label: String,
}

impl Artifact {
    pub fn new(name: impl Into<String>, size_label: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            size_label: size_label.into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub eco: Eco,
    pub root: FolderFilter,
    pub path: String,
    pub artifacts: Vec<Artifact>,
    pub size_gb: f32,
    pub strategy: StrategyKind,
    pub strategy_label: String,
    pub warning: Option<String>,
    pub selected: bool,
    pub cleaned: bool,
}

impl Project {
    pub fn size_label(&self) -> String {
        if self.cleaned {
            format_gb(0.0)
        } else {
            format_gb(self.size_gb)
        }
    }

    pub fn search_matches(&self, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        query.is_empty()
            || self.name.to_lowercase().contains(&query)
            || self.path.to_lowercase().contains(&query)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CleanReport {
    pub count: usize,
    pub freed_gb: f32,
}

impl CleanReport {
    pub fn is_empty(self) -> bool {
        self.count == 0
    }
}

pub fn format_gb(amount: f32) -> String {
    format!("{amount:.2} GB")
}

pub fn visible_indices(
    projects: &[Project],
    folder: FolderFilter,
    eco: EcoFilter,
    query: &str,
) -> Vec<usize> {
    projects
        .iter()
        .enumerate()
        .filter(|(_, project)| {
            folder.matches(project.root)
                && eco.matches(project.eco.group())
                && project.search_matches(query)
        })
        .map(|(index, _)| index)
        .collect()
}

pub fn all_visible_selected(projects: &[Project], visible: &[usize]) -> bool {
    !visible.is_empty()
        && visible
            .iter()
            .all(|&index| projects[index].selected || projects[index].cleaned)
}

pub fn set_all_visible_selected(projects: &mut [Project], visible: &[usize], selected: bool) {
    for &index in visible {
        if !projects[index].cleaned {
            projects[index].selected = selected;
        }
    }
}

pub fn select_only(projects: &mut [Project], index: usize) {
    for (current, project) in projects.iter_mut().enumerate() {
        project.selected = current == index && !project.cleaned;
    }
}

pub fn total_reclaimable_gb(projects: &[Project]) -> f32 {
    projects
        .iter()
        .filter(|project| !project.cleaned)
        .map(|project| project.size_gb)
        .fold(0.0, |total, size| total + size)
}

pub fn selected_size_gb(projects: &[Project]) -> f32 {
    projects
        .iter()
        .filter(|project| project.selected && !project.cleaned)
        .map(|project| project.size_gb)
        .fold(0.0, |total, size| total + size)
}

pub fn selected_count(projects: &[Project]) -> usize {
    projects
        .iter()
        .filter(|project| project.selected && !project.cleaned)
        .count()
}

/// Mark selected projects clean and report the mock reclaim result.
pub fn clean_selected(projects: &mut [Project]) -> CleanReport {
    let mut report = CleanReport {
        count: 0,
        freed_gb: 0.0,
    };

    for project in projects {
        if project.selected && !project.cleaned {
            project.cleaned = true;
            project.selected = false;
            report.count += 1;
            report.freed_gb += project.size_gb;
        }
    }

    report
}

pub fn mock_projects() -> Vec<Project> {
    vec![
        Project {
            id: "p1".into(),
            name: "gpui-experiments".into(),
            eco: Eco::Rust,
            root: FolderFilter::Oss,
            path: "~/Developer/oss/gpui-experiments".into(),
            artifacts: vec![Artifact::new("target/", "4.80 GB")],
            size_gb: 4.80,
            strategy: StrategyKind::Cli,
            strategy_label: "CLI: cargo clean".into(),
            warning: None,
            selected: true,
            cleaned: false,
        },
        Project {
            id: "p2".into(),
            name: "mobile-wallet-app".into(),
            eco: Eco::Flutter,
            root: FolderFilter::Work,
            path: "~/Developer/work/mobile-wallet-app".into(),
            artifacts: vec![
                Artifact::new("build/", "2.40 GB"),
                Artifact::new(".dart_tool/", "0.80 GB"),
            ],
            size_gb: 3.20,
            strategy: StrategyKind::Warn,
            strategy_label: "Fallback: Manual Delete".into(),
            warning: Some(
                "Flutter SDK not found in PATH for \"mobile-wallet-app\" — falling back to \
                 direct removal of build/ & .dart_tool/."
                    .into(),
            ),
            selected: true,
            cleaned: false,
        },
        Project {
            id: "p3".into(),
            name: "ecommerce-storefront".into(),
            eco: Eco::Node,
            root: FolderFilter::Work,
            path: "~/Developer/work/ecommerce-storefront".into(),
            artifacts: vec![
                Artifact::new("node_modules/", "1.55 GB"),
                Artifact::new(".next/", "0.45 GB"),
            ],
            size_gb: 2.00,
            strategy: StrategyKind::Manual,
            strategy_label: "Direct FS Remove".into(),
            warning: None,
            selected: true,
            cleaned: false,
        },
        Project {
            id: "p4".into(),
            name: "physics-engine".into(),
            eco: Eco::Cpp,
            root: FolderFilter::Sandbox,
            path: "~/sandbox/physics-engine".into(),
            artifacts: vec![
                Artifact::new("build/", "1.72 GB"),
                Artifact::new(".cache/", "0.28 GB"),
            ],
            size_gb: 2.00,
            strategy: StrategyKind::Cli,
            strategy_label: "CLI: cmake --target clean".into(),
            warning: None,
            selected: false,
            cleaned: false,
        },
        Project {
            id: "p5".into(),
            name: "billing-portal".into(),
            eco: Eco::Laravel,
            root: FolderFilter::Work,
            path: "~/Developer/work/billing-portal".into(),
            artifacts: vec![
                Artifact::new("vendor/", "0.54 GB"),
                Artifact::new("node_modules/", "0.35 GB"),
            ],
            size_gb: 0.89,
            strategy: StrategyKind::Manual,
            strategy_label: "Direct FS Remove".into(),
            warning: None,
            selected: true,
            cleaned: false,
        },
        Project {
            id: "p6".into(),
            name: "dart-api-server".into(),
            eco: Eco::Dart,
            root: FolderFilter::Sandbox,
            path: "~/sandbox/dart-api-server".into(),
            artifacts: vec![
                Artifact::new(".dart_tool/", "0.29 GB"),
                Artifact::new("build/", "0.13 GB"),
            ],
            size_gb: 0.42,
            strategy: StrategyKind::Manual,
            strategy_label: "Pure Dart: Direct Remove".into(),
            warning: None,
            selected: false,
            cleaned: false,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_search_and_summaries() {
        let projects = mock_projects();
        let visible = visible_indices(&projects, FolderFilter::Work, EcoFilter::All, "wallet");
        assert_eq!(visible, vec![1]);

        let total_visible = visible_indices(&projects, FolderFilter::All, EcoFilter::Rust, "");
        assert_eq!(total_visible, vec![0]);
        assert!((total_reclaimable_gb(&projects) - 13.31).abs() < 0.001);
        assert_eq!(selected_count(&projects), 4);
    }

    #[test]
    fn emptied_totals_are_positive_zero() {
        let mut projects = mock_projects();
        let visible = visible_indices(&projects, FolderFilter::All, EcoFilter::All, "");
        set_all_visible_selected(&mut projects, &visible, true);
        clean_selected(&mut projects);

        assert_eq!(selected_count(&projects), 0);
        assert_eq!(total_reclaimable_gb(&projects), 0.0);
        assert_eq!(selected_size_gb(&projects), 0.0);
        assert!(!total_reclaimable_gb(&projects).is_sign_negative());
        assert!(!selected_size_gb(&projects).is_sign_negative());
    }

    #[test]
    fn selecting_and_cleaning_mocks_share_the_same_behavior() {
        let mut projects = mock_projects();
        let visible = visible_indices(&projects, FolderFilter::All, EcoFilter::All, "");
        set_all_visible_selected(&mut projects, &visible, true);
        assert!(all_visible_selected(&projects, &visible));

        select_only(&mut projects, 0);
        let report = clean_selected(&mut projects);
        assert_eq!(report.count, 1);
        assert!((report.freed_gb - 4.80).abs() < f32::EPSILON);
        assert!(projects[0].cleaned);
        assert!(!projects[0].selected);
    }
}
