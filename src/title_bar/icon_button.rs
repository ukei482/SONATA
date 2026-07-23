use gpui::*;
use gpui_component::*;

#[derive(IntoElement)]
pub struct IconButton {
    id: SharedString,
    icon: IconName,
    window_control_area: Option<WindowControlArea>,
    hover_color: Option<Hsla>,
}

impl IconButton {
    pub fn new(id: impl Into<SharedString>, icon: IconName, hover_color: Option<Hsla>) -> Self {
        Self {
            id: id.into(),
            icon,
            window_control_area: None,
            hover_color,
        }
    }

    pub fn window_control_area(mut self, area: WindowControlArea) -> Self {
        self.window_control_area = Some(area);
        self
    }
}

impl RenderOnce for IconButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let hover_color = self.hover_color.unwrap_or(cx.theme().danger);

        div()
            .id(self.id)
            .w(px(32.0))
            .h_flex()
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(|style| style.bg(hover_color))
            .child(Icon::new(self.icon).small())
    }
}
