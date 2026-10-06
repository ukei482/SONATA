mod assets;
mod main_component;
mod parts;
mod root;
mod title_bar;

use assets::Assets;
use gpui::*;
use root::Root;
use title_bar::AppControls;

fn main() {
    Application::new().with_assets(Assets).run(|cx: &mut App| {
        gpui_component::init(cx);

        let bounds = Bounds::centered(None, size(px(900.0), px(900.0)), cx);
        let app_controls = cx.new(|_| AppControls::new());
        cx.open_window(
            WindowOptions {
                titlebar: Some(TitlebarOptions {
                    title: Some("Sonata".into()),
                    appears_transparent: true,
                    traffic_light_position: None,
                }),
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            move |_, cx| cx.new(|_| Root::new(app_controls)),
        )
        .unwrap();
        cx.activate(true);
    });
}
