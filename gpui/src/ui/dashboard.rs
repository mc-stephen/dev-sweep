use std::path::PathBuf;
use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::component::input::InputState;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Entity, FontWeight, IntoElement, PathPromptOptions, SharedString, Window, div, px,
    rgba,
};

use crate::data::{
    clean_selected, mock_projects, select_only, selected_count, selected_size_gb,
    set_all_visible_selected as select_all_visible, total_reclaimable_gb, visible_indices,
};
use crate::prefs::{Prefs, display_path};
use crate::scan::ScanSession;
use crate::ui::data::{EcoFilter, FolderFilter, Page, Project};
use crate::ui::pages::{projects, scan, settings};
use crate::utils::core::theme::AppTheme;
use crate::utils::widgets::text_btn::{primary_button, secondary_button};

pub struct App {
    pub page: Page,
    pub page_before_settings: Page,

    pub dark: bool,
    pub accent: u32,
    pub prefs: Prefs,

    // Scan screen state. The scan itself is simulated in `start_scan`.
    pub scan_running: bool,
    pub scan_progress: f32,
    pub scan_path: String,
    pub scan_folder: PathBuf,
    pub remember_scan_folder: bool,

    // Projects screen state.
    pub projects: Vec<Project>,
    pub folder_filter: FolderFilter,
    pub eco_filter: EcoFilter,
    pub search_input: Entity<InputState>,

    // Settings screen state.
    pub prefer_cli: bool,
    pub fallback_direct: bool,
    pub use_trash: bool,

    pub modal_open: bool,
    pub toast: Option<String>,
    pub toast_seq: u64,
}

impl App {
    pub fn new(prefs: Prefs, search_input: Entity<InputState>, cx: &mut Context<Self>) -> Self {
        cx.observe(&search_input, |_, _, cx| cx.notify()).detach();

        let scan_folder = prefs.resolved_scan_folder();
        let scan_path = display_path(&scan_folder);
        let dark = prefs.dark;
        let accent = prefs.accent;
        let remember_scan_folder = prefs.remember_scan_folder;
        let prefer_cli = prefs.prefer_cli;
        let fallback_direct = prefs.fallback_direct;
        let use_trash = prefs.use_trash;

        Self {
            page: Page::Scan,
            page_before_settings: Page::Scan,

            dark,
            accent,
            prefs,

            scan_running: false,
            scan_progress: 0.0,
            scan_path,
            scan_folder,
            remember_scan_folder,

            projects: mock_projects(),
            folder_filter: FolderFilter::All,
            eco_filter: EcoFilter::All,
            search_input,

            prefer_cli,
            fallback_direct,
            use_trash,

            modal_open: false,
            toast: None,
            toast_seq: 0,
        }
    }

    // ---------------------------------------------------------------------
    // Theme
    // ---------------------------------------------------------------------

    pub fn set_theme(&mut self, dark: bool, cx: &mut Context<Self>) {
        self.dark = dark;
        let mut theme = AppTheme::dark();
        if !dark {
            theme = theme.light();
        }
        theme.set_accent(self.accent);
        theme.apply(cx);
        self.persist_prefs(cx);
        cx.notify();
    }

    pub fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        self.set_theme(!self.dark, cx);
    }

    pub fn set_accent(&mut self, hex: u32, cx: &mut Context<Self>) {
        self.accent = hex;
        let mut theme = AppTheme::dark();
        if !self.dark {
            theme = theme.light();
        }
        theme.set_accent(hex);
        theme.apply(cx);
        self.persist_prefs(cx);
        cx.notify();
    }

    /// Keep the on-disk prefs in step with the in-memory state. The accent,
    /// theme, and scan folder are all small enough to rewrite on each change.
    fn persist_prefs(&mut self, cx: &mut Context<Self>) {
        self.prefs.dark = self.dark;
        self.prefs.accent = self.accent;
        self.prefs.remember_scan_folder = self.remember_scan_folder;
        self.prefs.last_scan_folder = if self.remember_scan_folder {
            Some(self.scan_folder.clone())
        } else {
            None
        };
        self.prefs.prefer_cli = self.prefer_cli;
        self.prefs.fallback_direct = self.fallback_direct;
        self.prefs.use_trash = self.use_trash;

        if let Err(error) = self.prefs.save() {
            self.show_toast(format!("Couldn't save settings: {error}"), cx);
        }
    }

    // ---------------------------------------------------------------------
    // Scan folder
    // ---------------------------------------------------------------------

    pub fn scan_folder_label(&self) -> String {
        display_path(&self.scan_folder)
    }

    pub fn choose_scan_folder(&mut self, cx: &mut Context<Self>) {
        if self.scan_running {
            return;
        }

        let receiver = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Choose a folder to scan".into()),
        });

        cx.spawn(async move |this, cx| match receiver.await {
            Ok(Ok(Some(paths))) => {
                if let Some(path) = paths.into_iter().next() {
                    this.update(cx, |app, cx| app.set_scan_folder(path, cx))
                        .ok();
                }
            }
            Ok(Ok(None)) => {}
            Ok(Err(error)) => {
                this.update(cx, |app, cx| {
                    app.show_toast(format!("Could not open the folder picker: {error}"), cx);
                })
                .ok();
            }
            Err(_) => {}
        })
        .detach();
    }

    pub fn set_scan_folder(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if !path.is_dir() {
            self.show_toast("That folder is no longer available.", cx);
            return;
        }

        self.scan_folder = path;
        self.scan_path = display_path(&self.scan_folder);
        self.persist_prefs(cx);
        cx.notify();
    }

    pub fn set_remember_scan_folder(&mut self, remember: bool, cx: &mut Context<Self>) {
        self.remember_scan_folder = remember;
        self.persist_prefs(cx);
        cx.notify();
    }

    pub fn set_prefer_cli(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.prefer_cli = enabled;
        self.persist_prefs(cx);
        cx.notify();
    }

    pub fn set_fallback_direct(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.fallback_direct = enabled;
        self.persist_prefs(cx);
        cx.notify();
    }

    pub fn set_use_trash(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.use_trash = enabled;
        self.persist_prefs(cx);
        cx.notify();
    }

    // ---------------------------------------------------------------------
    // Navigation
    // ---------------------------------------------------------------------

    pub fn toggle_settings(&mut self, cx: &mut Context<Self>) {
        if self.page == Page::Settings {
            self.page = self.page_before_settings;
        } else {
            self.page_before_settings = self.page;
            self.page = Page::Settings;
        }
        cx.notify();
    }

    pub fn go_to_scan(&mut self, cx: &mut Context<Self>) {
        self.page = Page::Scan;
        self.scan_running = false;
        self.scan_progress = 0.0;
        self.scan_path = self.scan_folder_label();
        cx.notify();
    }

    // ---------------------------------------------------------------------
    // Simulated scan
    // ---------------------------------------------------------------------

    pub fn start_scan(&mut self, cx: &mut Context<Self>) {
        if self.scan_running {
            return;
        }
        self.scan_running = true;
        self.scan_progress = 0.0;
        self.scan_path = self.scan_folder_label();
        cx.notify();

        let mut session = ScanSession::new(self.scan_folder.clone());
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(75))
                    .await;

                let progress = session.tick();
                let complete = progress.complete;
                if this
                    .update(cx, |app, cx| {
                        app.scan_progress = progress.progress;
                        app.scan_path = progress.path;
                        cx.notify();
                    })
                    .is_err()
                {
                    return;
                }

                if complete {
                    break;
                }
            }

            cx.background_executor()
                .timer(Duration::from_millis(250))
                .await;

            this.update(cx, |app, cx| {
                app.scan_running = false;
                app.scan_progress = 0.0;
                app.page = Page::Projects;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    // ---------------------------------------------------------------------
    // Selection + sweep
    // ---------------------------------------------------------------------

    pub fn visible_indices(&self, cx: &Context<Self>) -> Vec<usize> {
        let query = self.search_input.read(cx).value();
        visible_indices(&self.projects, self.folder_filter, self.eco_filter, &query)
    }

    pub fn all_visible_selected(&self, cx: &Context<Self>) -> bool {
        let visible = self.visible_indices(cx);
        crate::data::all_visible_selected(&self.projects, &visible)
    }

    pub fn set_all_visible_selected(&mut self, selected: bool, cx: &mut Context<Self>) {
        let visible = self.visible_indices(cx);
        select_all_visible(&mut self.projects, &visible, selected);
        cx.notify();
    }

    pub fn set_project_selected(&mut self, index: usize, selected: bool, cx: &mut Context<Self>) {
        if let Some(project) = self.projects.get_mut(index)
            && !project.cleaned
        {
            project.selected = selected;
            cx.notify();
        }
    }

    pub fn total_reclaimable(&self) -> f32 {
        total_reclaimable_gb(&self.projects)
    }

    pub fn selected_size(&self) -> f32 {
        selected_size_gb(&self.projects)
    }

    pub fn selected_count(&self) -> usize {
        selected_count(&self.projects)
    }

    pub fn open_clean_modal(&mut self, cx: &mut Context<Self>) {
        if self.selected_count() == 0 {
            self.show_toast("Select at least one project to sweep.", cx);
        } else {
            self.modal_open = true;
            cx.notify();
        }
    }

    /// The per-row Sweep button selects just that project and opens the
    /// confirmation modal.
    pub fn open_single_clean(&mut self, index: usize, cx: &mut Context<Self>) {
        select_only(&mut self.projects, index);
        if self.selected_count() > 0 {
            self.modal_open = true;
        }
        cx.notify();
    }

    pub fn confirm_sweep(&mut self, cx: &mut Context<Self>) {
        self.modal_open = false;
        let report = clean_selected(&mut self.projects);

        if report.is_empty() {
            self.show_toast("Nothing selected to sweep.", cx);
        } else {
            let plural = if report.count == 1 { "" } else { "s" };
            self.show_toast(
                format!(
                    "Swept {} project{plural} — freed {:.2} GB!",
                    report.count, report.freed_gb
                ),
                cx,
            );
        }
    }

    pub fn show_toast(&mut self, message: impl Into<String>, cx: &mut Context<Self>) {
        self.toast_seq = self.toast_seq.wrapping_add(1);
        let seq = self.toast_seq;
        self.toast = Some(message.into());
        cx.notify();

        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(3)).await;
            this.update(cx, |app, cx| {
                if app.toast_seq == seq {
                    app.toast = None;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    // ---------------------------------------------------------------------
    // Chrome
    // ---------------------------------------------------------------------

    fn clean_modal(&self, theme: &AppTheme, cx: &mut Context<Self>) -> AnyElement {
        let count = self.selected_count();
        let size = self.selected_size();
        let warnings: Vec<String> = self
            .projects
            .iter()
            .filter(|project| project.selected && !project.cleaned)
            .filter_map(|project| project.warning.clone())
            .collect();

        let header = div()
            .flex()
            .items_start()
            .gap(px(12.0))
            .child(
                div()
                    .flex_shrink_0()
                    .size(px(38.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(10.0))
                    .bg(theme.warning_soft)
                    .border_1()
                    .border_color(theme.warning_border)
                    .child(
                        Icon::new(IconName::TriangleAlert)
                            .with_size(px(19.0))
                            .text_color(theme.warning),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.0))
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(px(16.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child("Confirm Artifact Sweep"),
                    )
                    .child(
                        div()
                            .text_size(px(12.5))
                            .line_height(gpui_kit::relative(1.45))
                            .text_color(theme.text_secondary)
                            .child(
                                "Review cleanup strategies and fallback notices before proceeding.",
                            ),
                    ),
            );

        let summary = div()
            .flex()
            .items_center()
            .justify_between()
            .px(px(14.0))
            .py(px(10.0))
            .rounded(px(9.0))
            .bg(theme.bg_surface)
            .border_1()
            .border_color(theme.border_subtle)
            .child(
                div()
                    .text_size(px(12.5))
                    .text_color(theme.text_secondary)
                    .child(format!(
                        "{count} project{} selected",
                        if count == 1 { "" } else { "s" }
                    )),
            )
            .child(
                div()
                    .font_family("Menlo")
                    .text_size(px(12.5))
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme.primary)
                    .child(format!("{size:.2} GB to free")),
            );

        let warning_list =
            div()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .when(!warnings.is_empty(), |this| {
                    this.children(warnings.into_iter().map(|warning| {
                        div()
                            .flex()
                            .items_start()
                            .gap(px(7.0))
                            .px(px(10.0))
                            .py(px(8.0))
                            .rounded(px(7.0))
                            .bg(theme.warning_soft)
                            .border_1()
                            .border_color(theme.warning_border)
                            .text_size(px(11.0))
                            .line_height(gpui_kit::relative(1.4))
                            .text_color(theme.warning)
                            .child(
                                Icon::new(IconName::TriangleAlert)
                                    .with_size(px(12.0))
                                    .flex_shrink_0(),
                            )
                            .child(warning)
                    }))
                });

        let footer = div()
            .flex()
            .items_center()
            .justify_end()
            .gap(px(8.0))
            .child(
                secondary_button("modal-cancel", "Cancel").on_click(cx.listener(
                    |app, _: &gpui_kit::ClickEvent, _, cx| {
                        app.modal_open = false;
                        cx.notify();
                    },
                )),
            )
            .child(
                primary_button("modal-confirm", "Run Sweep Now")
                    .icon(Icon::new(IconName::Trash).with_size(px(13.0)))
                    .on_click(cx.listener(|app, _: &gpui_kit::ClickEvent, _, cx| {
                        app.confirm_sweep(cx);
                    })),
            );

        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgba(0x000000A8))
            .child(
                div()
                    .w(px(460.0))
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .p(px(20.0))
                    .rounded(px(16.0))
                    .bg(theme.bg_elevated)
                    .border_1()
                    .border_color(theme.border_default)
                    .shadow_2xl()
                    .child(header)
                    .child(summary)
                    .child(warning_list)
                    .child(footer),
            )
            .into_any_element()
    }

    fn toast_view(&self, message: &str, theme: &AppTheme) -> AnyElement {
        div()
            .absolute()
            .bottom(px(20.0))
            .right(px(20.0))
            .flex()
            .items_center()
            .gap(px(9.0))
            .px(px(14.0))
            .py(px(11.0))
            .rounded(px(9.0))
            .bg(theme.bg_elevated)
            .border_1()
            .border_color(theme.border_default)
            .shadow_lg()
            .child(
                Icon::new(IconName::Check)
                    .with_size(px(14.0))
                    .text_color(theme.success),
            )
            .child(
                div()
                    .text_size(px(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.text_primary)
                    .child(SharedString::from(message.to_string())),
            )
            .into_any_element()
    }
}

impl Render for App {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<AppTheme>().clone();

        let content: AnyElement = match self.page {
            Page::Scan => scan::render(self, cx),
            Page::Projects => projects::render(self, cx),
            Page::Settings => settings::render(self, cx),
        };

        let mut root = div()
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .overflow_hidden()
            .bg(theme.bg_window)
            .text_color(theme.text_primary)
            .font_family(".SystemUIFont")
            .text_size(px(13.5))
            .child(crate::utils::widgets::title_bar::title_bar(self, cx))
            .child(content);

        if self.modal_open {
            root = root.child(self.clean_modal(&theme, cx));
        }

        if let Some(message) = self.toast.clone() {
            root = root.child(self.toast_view(&message, &theme));
        }

        root
    }
}
