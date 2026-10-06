use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_component::*;

#[derive(IntoElement)]
pub struct Button {
    id: SharedString,
    icon: Option<IconName>,
    label: Option<SharedString>,
    window_control_area: Option<WindowControlArea>,
    hover_color: Option<Hsla>,
    on_click: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
    style: StyleRefinement,
}

impl Button {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon: None,
            label: None,
            window_control_area: None,
            hover_color: None,
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn window_control_area(mut self, area: WindowControlArea) -> Self {
        self.window_control_area = Some(area);
        self
    }

    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }

    pub fn hover_color(mut self, color: Hsla) -> Self {
        self.hover_color = Some(color);
        self
    }
}

impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Button {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let hover_color = self.hover_color.unwrap_or(cx.theme().secondary_hover);

        let mut base = div()
            .id(self.id)
            .h_flex()
            .w(px(32.0))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .hover(|style| style.bg(hover_color))
            .when_some(self.icon, |this, icon| this.child(Icon::new(icon).small()))
            .gap_1()
            .when_some(self.label, |this, label| this.child(label))
            .refine_style(&self.style);

        if let Some(area) = self.window_control_area {
            base = base.window_control_area(area);
        }

        if let Some(on_click) = self.on_click {
            base = base.on_click(on_click);
        }

        base
    }
}
