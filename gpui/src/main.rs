use gpui_kit::component::input::InputState;
use gpui_kit::*;

use crate::prefs::Prefs;
use crate::ui::dashboard::App;
use crate::utils::core::design_token::DesignToken;
use crate::utils::core::theme::AppTheme;

mod data;
mod prefs;
mod scan;

mod utils {
    pub mod core {
        pub mod design_token;
        pub mod theme;
    }

    pub mod widgets;
}

mod ui {
    pub mod dashboard;
    pub mod data;
    pub mod pages {
        pub mod projects;
        pub mod scan;
        pub mod settings;
    }
}

fn main() {
    application().with_assets(assets::AllAssets).run(|cx| {
        init(cx);

        let prefs = Prefs::load();
        let mut theme = AppTheme::dark();
        if !prefs.dark {
            theme = theme.light();
        }
        theme.set_accent(prefs.accent);
        theme.apply(cx);
        cx.set_global(DesignToken::default());

        let bounds = Bounds::centered(None, size(px(960.), px(620.0)), cx);
        let app_prefs = prefs.clone();
        cx.open_window(
            WindowOptions {
                is_resizable: false,
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("sweep_box".into()),
                    appears_transparent: true,
                    traffic_light_position: None,
                }),
                ..Default::default()
            },
            move |window, cx| {
                let search_input = cx.new(|cx| {
                    let mut state = InputState::new(window, cx);
                    state.set_placeholder("Filter by project name or path...", window, cx);
                    state
                });

                cx.new(|cx| App::new(app_prefs, search_input, cx))
            },
        )
        .expect("Failed to open window");
    });
}
