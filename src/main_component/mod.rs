use gpui::*;
use gpui_component::*;

#[derive(IntoElement)]
pub struct MainComponent {}

impl RenderOnce for MainComponent {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        div().size_full().bg(cx.theme().background)
    }
}
