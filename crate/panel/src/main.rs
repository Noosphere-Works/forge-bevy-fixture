//! A window with one line of text.

use gpui_kit::{
    App, AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _, Window,
    WindowOptions, application, div, init, open_window,
};

struct Panel;

impl Render for Panel {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().p_4().child("Fixture Panel")
    }
}

fn main() {
    application().run(|cx: &mut App| {
        init(cx);

        let options = WindowOptions {
            // The window's class, by which a Linux desktop matches it to its
            // launcher entry.
            app_id: Some(env!("CARGO_PKG_NAME").to_owned()),
            ..WindowOptions::default()
        };

        if let Err(error) = open_window(options, cx, |_, cx| cx.new(|_| Panel)) {
            eprintln!("the window did not open: {error:#}");
            cx.quit();
        }
    });
}
