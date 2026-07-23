use crate::title_bar::TitleBar;
use gpui::*;

pub struct Root {}

impl Render for Root {
    fn render(&mut self, _cx_window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div().flex().flex_col().size_full().child(TitleBar {})
    }
}
