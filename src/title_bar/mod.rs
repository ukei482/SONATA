mod icon_button;
mod window_controls;

use crate::title_bar::icon_button::IconButton;
use gpui::*;
use gpui_component::*;

#[derive(IntoElement)]
pub struct TitleBar {}

impl RenderOnce for TitleBar {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .w_full()
            .h(px(32.0))
            .bg(_cx.theme().title_bar)
            //
            // Right　buttons
            //
            .child(
                IconButton::new("Minimize-button", IconName::WindowMinimize, None)
                    .window_control_area(WindowControlArea::Min),
            )
            .child(
                IconButton::new("Maximize-button", IconName::WindowMaximize, None)
                    .window_control_area(WindowControlArea::Max),
            )
            .child(
                IconButton::new("Close-button", IconName::WindowClose, None)
                    .window_control_area(WindowControlArea::Close),
            )
    }
}
