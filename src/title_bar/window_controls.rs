use gpui::*;
use gpui_component::*;

use crate::parts::Button;

#[derive(IntoElement)]
pub struct WindowControls {}

impl RenderOnce for WindowControls {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .child(
                Button::new("minimize_button")
                    .icon(IconName::WindowMinimize)
                    .window_control_area(WindowControlArea::Min),
            )
            .child(
                Button::new("maximize_button")
                    .icon(IconName::WindowMaximize)
                    .window_control_area(WindowControlArea::Max),
            )
            .child(
                Button::new("close_button")
                    .icon(IconName::WindowClose)
                    .hover_color(_cx.theme().danger)
                    .window_control_area(WindowControlArea::Close),
            )
    }
}
