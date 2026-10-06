mod app_controls;
mod window_controls;

use crate::title_bar::window_controls::WindowControls;

pub use app_controls::AppControls;

use gpui::WindowControlArea::Drag;
use gpui::*;
use gpui_component::*;

#[derive(IntoElement)]
pub struct TitleBar {
    app_controls: Entity<AppControls>,
}

impl TitleBar {
    pub fn new(app_controls: Entity<AppControls>) -> Self {
        Self { app_controls }
    }
}

impl RenderOnce for TitleBar {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .w_full()
            .h(px(32.0))
            .bg(_cx.theme().title_bar)
            .child(self.app_controls)
            .child(div().flex().flex_1().window_control_area(Drag))
            .child(WindowControls {})
    }
}
