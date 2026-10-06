use crate::parts::Button;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_component::*;

pub struct PopupButton {
    id: SharedString,
    icon: Option<IconName>,
    label: Option<SharedString>,
    hover_color: Option<Hsla>,
    items: Vec<SharedString>,
    is_open: bool,
    style: StyleRefinement,
}

impl PopupButton {
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon: None,
            label: None,
            hover_color: None,
            items: Vec::new(),
            is_open: false,
            style: StyleRefinement::default(),
        }
    }

    pub fn add_item(mut self, item: impl Into<SharedString>) -> Self {
        self.items.push(item.into());
        self
    }

    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn hover_color(mut self, color: Hsla) -> Self {
        self.hover_color = Some(color);
        self
    }
}

impl Styled for PopupButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Render for PopupButton {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .relative()
            .child(
                Button::new(self.id.clone())
                    .when_some(self.icon.clone(), |this, icon| this.icon(icon))
                    .when_some(self.label.clone(), |this, label| this.label(label))
                    .when_some(self.hover_color.clone(), |this, color| {
                        this.hover_color(color)
                    })
                    .refine_style(&self.style)
                    .on_click(cx.listener(|this, _event, _window, cx| {
                        this.is_open = !this.is_open;
                        cx.notify();
                    })),
            )
            .when(self.is_open, |this| {
                this.child(deferred(
                    anchored()
                        .anchor(Corner::TopLeft)
                        .snap_to_window_with_margin(px(8.0))
                        .child(
                            div()
                                .occlude()
                                .children(self.items.iter().map(|item| item.clone())),
                        ),
                ))
            })
    }
}
