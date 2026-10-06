use crate::main_component::MainComponent;
use crate::title_bar::AppControls;
use crate::title_bar::TitleBar;
use gpui::*;

pub struct Root {
    app_controls: Entity<AppControls>,
}

impl Root {
    pub fn new(app_controls: Entity<AppControls>) -> Self {
        Self { app_controls }
    }
}

impl Render for Root {
    fn render(&mut self, _cx_window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(TitleBar::new(self.app_controls.clone()))
            .child(MainComponent {})
    }
}
