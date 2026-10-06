use crate::parts::Button;
use crate::parts::PopupButton;

use gpui::*;
use gpui_component::*;

pub struct AppControls {
    is_hamburger_open: bool,
}

impl AppControls {
    pub fn new() -> Self {
        Self {
            is_hamburger_open: false,
        }
    }
}

impl Render for AppControls {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.is_hamburger_open == false {
            div()
                .flex()
                .flex_row()
                .child(
                    Button::new("hamburger")
                        .icon(IconName::Menu)
                        .on_click(cx.listener(|this, _event, _window, cx| {
                            this.is_hamburger_open = !this.is_hamburger_open;
                            cx.notify();
                        })),
                )
                .child(Button::new("settings").icon(IconName::Settings))
        } else {
            let file_menu = PopupButton::new("file-menu")
                .label("File")
                .w(px(50.0))
                .add_item("Open")
                .add_item("Save")
                .add_item("Create New File");

            div()
                .flex()
                .flex_row()
                .on_mouse_down_out(cx.listener(|this, _event, _window, cx| {
                    this.is_hamburger_open = false;
                    cx.notify();
                }))
                .child("File")
                .child("Edit")
        }
    }
}
