//! Minimal PlainUI form: a text input, an uncontrolled checkbox and a
//! button that reports both values. Run with:
//!
//! ```sh
//! cargo run --example form_demo -p plainui
//! ```

use plainui::gpui::prelude::*;
use plainui::gpui::{
    App, AppContext, Bounds, Context, Entity, IntoElement, Render, SharedString, Window,
    WindowBounds, WindowOptions, div, px, size,
};
use plainui::prelude::*;
use plainui::theme::Theme;

struct FormDemo {
    name: Entity<TextInputState>,
    agree: CheckboxHandle,
    status: SharedString,
}

impl FormDemo {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            name: cx.new(|cx| TextInputState::new(cx).placeholder("Your name")),
            agree: CheckboxHandle::new(false),
            status: "Fill in the form and press Submit.".into(),
        }
    }
}

impl Render for FormDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::light();
        let weak = cx.entity().downgrade();
        let name = self.name.clone();
        let agree = self.agree.clone();

        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .p(px(24.0))
            .child(Label::new("Sign up").theme(theme.clone()))
            .child(self.name.clone())
            .child(
                Checkbox::uncontrolled("agree", self.agree.clone()).label("I agree to the terms"),
            )
            .child(Button::new("Submit").on_click(move |_event, _window, app| {
                let _ = weak.update(app, |this, cx| {
                    let name = name.read(cx).value().to_string();
                    let agreed = agree.checked();
                    this.status = format!("name={name:?} agree={agreed}").into();
                    cx.notify();
                });
            }))
            .child(Label::new(self.status.clone()).theme(theme))
    }
}

fn main() {
    gpui_platform::application()
        .with_assets(plainui::icons::PlainUiAssets::new())
        .run(|cx: &mut App| {
            let _ = plainui::config::PlainUI::init(cx);
            plainui::components::bind_text_input_keys(cx);
            let bounds = Bounds::centered(None, size(px(420.0), px(320.0)), cx);
            let opening = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_window, cx| cx.new(FormDemo::new),
            );
            cx.spawn(async move |cx| {
                if opening.await.is_ok() {
                    cx.update(|cx| cx.activate(true));
                }
            })
            .detach();
        });
}
